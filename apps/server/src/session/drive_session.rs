use serde_json::Value;
use tokio::sync::mpsc;

use super::mappers::mapping_context::MappingContext;
use super::mappers::to_office_events::to_office_events;
use super::publish_session_event::publish_session_event;
use super::session_stage::SessionStage;
use crate::claude::claude_error::ClaudeError;
use crate::claude::session_connection::SessionConnection;

/// Hands the session each prompt and draws everything it reports, passing on each session id it
/// gives so the caller can resume it after a restart. It ends when the session does, or when the
/// prompts end and the session is let go.
pub async fn drive_session(
    connection: SessionConnection,
    mut prompts: mpsc::UnboundedReceiver<Value>,
    stage: &SessionStage,
    mut on_session_id: impl FnMut(&str),
) -> Result<(), ClaudeError> {
    let SessionConnection { session, mut messages } = connection;
    let seat_agent = |agent_name: &str| stage.floor_plan.seat(agent_name);
    let context = MappingContext {
        lead: &stage.lead,
        tasks: &stage.tasks,
        seat_agent: &seat_agent,
    };
    loop {
        tokio::select! {
            prompt = prompts.recv() => {
                let Some(prompt) = prompt else {
                    return Ok(());
                };
                session.send_prompt(prompt)?;
            }
            received = messages.recv() => {
                let Some(received) = received else {
                    return Ok(());
                };
                let received = received?;
                if let Some(session_id) = &received.session_id {
                    on_session_id(session_id);
                }
                for event in to_office_events(&received.message, &context) {
                    publish_session_event(&stage.events, event);
                }
            }
        }
    }
}
