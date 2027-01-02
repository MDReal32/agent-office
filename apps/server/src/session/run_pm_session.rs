use std::sync::Arc;

use serde_json::Value;
use tokio::sync::{mpsc, watch};

use super::coordinator_turns::CoordinatorTurns;
use super::lead_seat::LeadSeat;
use super::run_session_on_demand::run_session_on_demand;
use super::session_host::SessionHost;
use super::session_lead::SessionLead;
use super::session_stage::SessionStage;
use super::session_tools::SessionTools;
use super::task_registry::TaskRegistry;
use super::tool_denial::ToolDenial;
use crate::mcp::mcp_server::McpServer;
use crate::work::office_log::log_scope::LogScope;

/// Runs PM's session, which may use only what needs nobody's approval, and `own_tools` beside the
/// ones every session has. The coordinator of a repository in a home, whose talk has a name, has none
/// of those: they are for the home's own agents. Every one reads the office's log, that coordinator without
/// what is about other repositories.
pub async fn run_pm_session(
    tools: SessionTools,
    seats: watch::Receiver<Arc<LeadSeat>>,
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
    let mut servers = own_tools;
    let log_scope = if lead.conversation_id.is_none() {
        servers.insert(0, Arc::new(tools.office_tools_for(&lead.actor_id)));
        LogScope::Office
    } else {
        LogScope::Only(tools.floor_plan.repository_of(&lead.actor_id).unwrap_or_default())
    };
    servers.push(Arc::new(tools.log_for(log_scope)));
    let stage = SessionStage {
        lead,
        tasks,
        floor_plan: tools.floor_plan.clone(),
        events: tools.events.clone(),
        turns: Some(turns),
    };

    run_session_on_demand(tools, seats, SessionHost { approval, servers }, stage, prompts).await;
}
