use std::sync::Arc;

use serde_json::Value;
use tokio::sync::{mpsc, watch};

use super::build_agent_role::build_agent_role;
use super::lead_seat::LeadSeat;
use super::run_session_on_demand::run_session_on_demand;
use super::session_host::SessionHost;
use super::session_lead::SessionLead;
use super::session_stage::SessionStage;
use super::session_tools::SessionTools;
use super::task_registry::TaskRegistry;
use super::tool_denial::ToolDenial;
use super::writers::writer_approval::WriterApproval;
use crate::claude::claude_host::ClaudeHost;

/// Runs an agent's own session. A writer may change what its `writers` entry allows, and any other
/// agent may use only what needs nobody's approval.
pub async fn run_agent_conversation(tools: SessionTools, agent_id: String, prompts: mpsc::UnboundedReceiver<Value>) {
    let tasks = Arc::new(TaskRegistry::default());
    let writer = tools.writers.get(&agent_id).cloned();
    let role = build_agent_role(&agent_id, writer.as_ref());
    let denial = ToolDenial {
        events: tools.events.clone(),
        tasks: tasks.clone(),
        lead_id: agent_id.clone(),
    };
    let approval: Arc<dyn ClaudeHost> = match writer {
        Some(writer) => Arc::new(WriterApproval {
            workspace_root: tools.workspace_root.clone(),
            writer,
            denial,
        }),
        None => Arc::new(denial),
    };
    let stage = SessionStage {
        lead: SessionLead {
            actor_id: agent_id.clone(),
            conversation_id: Some(agent_id.clone()),
        },
        tasks,
        floor_plan: tools.floor_plan.clone(),
        events: tools.events.clone(),
        turns: None,
    };
    let host = SessionHost {
        approval,
        servers: vec![Arc::new(tools.office_tools_for(&agent_id))],
    };

    let seat = LeadSeat::new(tools.workspace_root.clone(), role);
    let (_seat_giver, seats) = watch::channel(Arc::new(seat));

    run_session_on_demand(tools, seats, host, stage, prompts).await;
}
