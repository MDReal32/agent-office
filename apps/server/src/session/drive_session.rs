use serde_json::Value;
use tokio::sync::mpsc;
use tokio::time::Instant;

use super::constants::{SESSION_IDLE_LIMIT, TURN_ASSIGNMENT};
use super::describe_turn_end::describe_turn_end;
use super::mappers::mapping_context::MappingContext;
use super::mappers::to_office_events::to_office_events;
use super::publish_session_event::publish_session_event;
use super::session_activity::SessionActivity;
use super::session_stage::SessionStage;
use crate::claude::backup_model::BackupModel;
use crate::claude::claude_error::ClaudeError;
use crate::claude::messages::claude_message::ClaudeMessage;
use crate::claude::session_connection::SessionConnection;
use crate::events::office_event::OfficeEvent;

/// Hands the session its first prompt and each later one, and draws everything it reports, passing on
/// each session id it gives so the caller can resume it. A turn its model's limit ends goes on with
/// `backup_model`. It returns, letting the session go, when there are no more prompts, when nothing has
/// happened for `SESSION_IDLE_LIMIT`, or once it is `told_to_go` and done with its turn, which leaves later
/// prompts to the next session. It fails when the session stops in the middle of its work.
pub async fn drive_session(
    connection: SessionConnection,
    first_prompt: Value,
    prompts: &mut mpsc::UnboundedReceiver<Value>,
    stage: &SessionStage,
    mut backup_model: BackupModel,
    told_to_go: impl Future<Output = ()>,
    mut on_session_id: impl FnMut(&str),
) -> Result<(), ClaudeError> {
    let SessionConnection { session, mut messages } = connection;
    let seat_agent = |agent_name: &str| stage.floor_plan.seat_beside(&stage.lead.actor_id, agent_name);
    let context = MappingContext {
        lead: &stage.lead,
        tasks: &stage.tasks,
        seat_agent: &seat_agent,
    };
    let mut activity = SessionActivity::default();
    activity.note_prompt();
    session.send_prompt(first_prompt)?;
    let mut last_heard = Instant::now();
    let mut is_turn_drawn = false;
    tokio::pin!(told_to_go);
    let mut has_to_go = false;
    loop {
        if has_to_go && activity.is_idle() {
            return Ok(());
        }
        tokio::select! {
            biased;
            () = &mut told_to_go, if !has_to_go => {
                has_to_go = true;
                continue;
            }
            prompt = prompts.recv(), if !has_to_go => {
                let Some(prompt) = prompt else {
                    return Ok(());
                };
                activity.note_prompt();
                session.send_prompt(prompt)?;
            }
            received = messages.recv() => {
                let Some(received) = received else {
                    return if activity.is_idle() { Ok(()) } else { Err(ClaudeError::Closed) };
                };
                let received = received?;
                activity.note_message(&received.message);
                if let Some(turns) = stage.turns.as_ref().filter(|_| activity.is_in_turn()) {
                    turns.note_going_on();
                    if !is_turn_drawn {
                        is_turn_drawn = true;
                        stage.events.publish(OfficeEvent::WorkStarted {
                            actor_id: stage.lead.actor_id.clone(),
                            task_id: format!("turn-{}", stage.lead.actor_id),
                            assignment: TURN_ASSIGNMENT.to_owned(),
                        });
                    }
                }
                if let Some(session_id) = &received.session_id {
                    on_session_id(session_id);
                }
                if backup_model.takes(&received.message) {
                    if matches!(received.message, ClaudeMessage::Result(_)) {
                        activity.note_prompt();
                        backup_model.take_over(session.as_ref()).await?;
                    }
                    last_heard = Instant::now();
                    continue;
                }
                if let ClaudeMessage::Assistant(assistant) = &received.message
                    && let (Some(author), Some(model)) = (context.author_of(assistant), assistant.model())
                {
                    stage.events.work().note_model(&author, model);
                }
                for event in to_office_events(&received.message, &context) {
                    publish_session_event(&stage.events, event);
                }
                if let (Some(turns), ClaudeMessage::Result(result)) = (&stage.turns, &received.message) {
                    turns.end(describe_turn_end(result));
                    is_turn_drawn = false;
                }
            }
            () = tokio::time::sleep_until(last_heard + SESSION_IDLE_LIMIT), if activity.is_idle() => {
                return Ok(());
            }
        }
        last_heard = Instant::now();
    }
}
