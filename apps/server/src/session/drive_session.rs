use serde_json::Value;
use tokio::sync::mpsc;
use tokio::time::Instant;

use super::constants::SESSION_IDLE_LIMIT;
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

/// Hands the session its first prompt and each later one, and draws everything it reports, passing on
/// each session id it gives so the caller can resume it. A turn its model's limit ends goes on with
/// `backup_model`. It returns, letting the session go, when
/// there are no more prompts or nothing has happened for `SESSION_IDLE_LIMIT`, and fails when the
/// session stops in the middle of its work.
pub async fn drive_session(
    connection: SessionConnection,
    first_prompt: Value,
    prompts: &mut mpsc::UnboundedReceiver<Value>,
    stage: &SessionStage,
    mut backup_model: BackupModel,
    mut on_session_id: impl FnMut(&str),
) -> Result<(), ClaudeError> {
    let SessionConnection { session, mut messages } = connection;
    let seat_agent = |agent_name: &str| stage.floor_plan.seat(agent_name);
    let context = MappingContext {
        lead: &stage.lead,
        tasks: &stage.tasks,
        seat_agent: &seat_agent,
    };
    let mut activity = SessionActivity::default();
    activity.note_prompt();
    session.send_prompt(first_prompt)?;
    let mut last_heard = Instant::now();
    loop {
        tokio::select! {
            prompt = prompts.recv() => {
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
                for event in to_office_events(&received.message, &context) {
                    publish_session_event(&stage.events, event);
                }
                if let (Some(turns), ClaudeMessage::Result(result)) = (&stage.turns, &received.message) {
                    turns.end(describe_turn_end(result));
                }
            }
            () = tokio::time::sleep_until(last_heard + SESSION_IDLE_LIMIT), if activity.is_idle() => {
                return Ok(());
            }
        }
        last_heard = Instant::now();
    }
}
