use std::sync::Arc;

use serde_json::Value;
use tokio::sync::{mpsc, watch};

use super::describe_session_failure::describe_session_failure;
use super::run_session_on_demand::run_session_on_demand;
use super::seat_agent::seat_agent;
use super::session_host::SessionHost;
use super::session_lead::SessionLead;
use super::session_stage::SessionStage;
use super::session_tools::SessionTools;
use super::task_registry::TaskRegistry;
use super::tool_denial::ToolDenial;
use super::writers::writer_approval::WriterApproval;
use crate::claude::claude_host::ClaudeHost;
use crate::work::office_log::log_scope::LogScope;

/// Runs an agent's own session. A writer may change what its `writers` entry allows, and any other
/// agent may use only what needs nobody's approval.
pub async fn run_agent_conversation(tools: SessionTools, agent_id: String, prompts: mpsc::UnboundedReceiver<Value>) {
    let tasks = Arc::new(TaskRegistry::default());
    let writer = tools.writers.get(&agent_id).cloned();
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
    let log_scope = tools
        .floor_plan
        .repository_of(&agent_id)
        .map_or(LogScope::Office, LogScope::Only);
    let host = SessionHost {
        approval,
        servers: vec![
            Arc::new(tools.office_tools_for(&agent_id)),
            Arc::new(tools.log_for(log_scope)),
        ],
    };

    let seat = match seat_agent(&tools, &agent_id) {
        Ok(seat) => seat,
        Err(error) => {
            tracing::error!(%error, agent_id, "the agent's repository can't be read");
            for event in describe_session_failure(&stage, None) {
                stage.events.publish(event);
            }
            return;
        }
    };
    let (_seat_giver, seats) = watch::channel(Arc::new(seat));

    run_session_on_demand(tools, seats, host, stage, prompts).await;
}
