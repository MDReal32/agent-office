use std::sync::Arc;

use serde_json::Value;
use tokio::sync::mpsc;

use super::build_session_options::build_session_options;
use super::drive_session::drive_session;
use super::session_lead::SessionLead;
use super::session_role::SessionRole;
use super::session_stage::SessionStage;
use super::session_tools::SessionTools;
use super::task_registry::TaskRegistry;
use super::tool_denial::ToolDenial;
use crate::events::office_event::OfficeEvent;
use crate::events::session_end_reason::SessionEndReason;

/// Runs PM's session until it ends, saving each new session id so a restart resumes it, and says
/// on the page how it ended.
pub async fn run_pm_session(
    tools: SessionTools,
    role: SessionRole,
    lead: SessionLead,
    resume: Option<String>,
    prompts: mpsc::UnboundedReceiver<Value>,
) {
    let tasks = Arc::new(TaskRegistry::default());
    let host = Arc::new(ToolDenial {
        events: tools.events.clone(),
        tasks: tasks.clone(),
        lead_id: lead.actor_id.clone(),
    });
    let mut saved_session_id = resume.clone();
    let options = build_session_options(&tools.workspace_root, &tools.agent_environment, resume, role);
    let stage = SessionStage {
        lead,
        tasks,
        floor_plan: tools.floor_plan.clone(),
        events: tools.events.clone(),
    };
    let remember = |session_id: &str| {
        if saved_session_id.as_deref() == Some(session_id) {
            return;
        }
        saved_session_id = Some(session_id.to_owned());
        if let Err(error) = tools.history.write_pm_session_id(session_id) {
            tracing::error!(%error, "PM's session id could not be saved");
        }
    };
    let outcome = match tools.claude.start(options, host).await {
        Ok(connection) => drive_session(connection, prompts, &stage, remember).await,
        Err(error) => Err(error),
    };
    let reason = match outcome {
        Ok(()) => SessionEndReason::Closed,
        Err(error) => {
            tracing::error!(%error, "PM's session stopped");
            SessionEndReason::Failed
        }
    };
    tools.events.publish(OfficeEvent::SessionEnded { reason });
}
