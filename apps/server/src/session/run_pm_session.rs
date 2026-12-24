use std::sync::Arc;

use serde_json::Value;
use tokio::sync::mpsc;

use super::run_session_on_demand::run_session_on_demand;
use super::session_lead::SessionLead;
use super::session_role::SessionRole;
use super::session_stage::SessionStage;
use super::session_tools::SessionTools;
use super::task_registry::TaskRegistry;
use super::tool_denial::ToolDenial;

/// Runs PM's session, which may use only what needs nobody's approval.
pub async fn run_pm_session(
    tools: SessionTools,
    role: SessionRole,
    lead: SessionLead,
    prompts: mpsc::UnboundedReceiver<Value>,
) {
    let tasks = Arc::new(TaskRegistry::default());
    let approval = Arc::new(ToolDenial {
        events: tools.events.clone(),
        tasks: tasks.clone(),
        lead_id: lead.actor_id.clone(),
    });
    let stage = SessionStage {
        lead,
        tasks,
        floor_plan: tools.floor_plan.clone(),
        events: tools.events.clone(),
    };

    run_session_on_demand(tools, role, approval, stage, prompts).await;
}
