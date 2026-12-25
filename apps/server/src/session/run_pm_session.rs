use std::sync::Arc;

use serde_json::Value;
use tokio::sync::mpsc;

use super::coordinator_turns::CoordinatorTurns;
use super::run_session_on_demand::run_session_on_demand;
use super::session_host::SessionHost;
use super::session_lead::SessionLead;
use super::session_role::SessionRole;
use super::session_stage::SessionStage;
use super::session_tools::SessionTools;
use super::task_registry::TaskRegistry;
use super::tool_denial::ToolDenial;
use crate::mcp::mcp_server::McpServer;

/// Runs PM's session, which may use only what needs nobody's approval, and `own_tools` beside the
/// ones every session has.
pub async fn run_pm_session(
    tools: SessionTools,
    role: SessionRole,
    lead: SessionLead,
    own_tools: Vec<Arc<dyn McpServer>>,
    turns: Arc<CoordinatorTurns>,
    prompts: mpsc::UnboundedReceiver<Value>,
) {
    let tasks = Arc::new(TaskRegistry::default());
    let approval = Arc::new(ToolDenial {
        events: tools.events.clone(),
        tasks: tasks.clone(),
        lead_id: lead.actor_id.clone(),
    });
    let mut servers: Vec<Arc<dyn McpServer>> = vec![Arc::new(tools.office_tools_for(&lead.actor_id))];
    servers.extend(own_tools);
    let stage = SessionStage {
        lead,
        tasks,
        floor_plan: tools.floor_plan.clone(),
        events: tools.events.clone(),
        turns: Some(turns),
    };

    run_session_on_demand(tools, role, SessionHost { approval, servers }, stage, prompts).await;
}
