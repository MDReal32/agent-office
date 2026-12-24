use std::sync::Arc;

use serde_json::Value;
use tokio::sync::mpsc;

use super::agent_conversation_registry::AgentConversationRegistry;
use super::build_agent_role::build_agent_role;
use super::build_session_options::build_session_options;
use super::drive_session::drive_session;
use super::find_resumable_session::find_resumable_session;
use super::session_lead::SessionLead;
use super::session_stage::SessionStage;
use super::session_tools::SessionTools;
use super::task_registry::TaskRegistry;
use super::tool_denial::ToolDenial;
use super::writers::writer_approval::WriterApproval;
use crate::claude::claude_host::ClaudeHost;
use crate::events::office_event::OfficeEvent;
use crate::events::work_finished_status::WorkFinishedStatus;

/// Runs an agent's own session until it ends or fails, saving each new session id so the next
/// conversation resumes it. When it ends it is forgotten, so the founder's next message to the agent
/// starts it again, resuming what it was told so far.
pub async fn run_agent_conversation(
    tools: SessionTools,
    agent_id: String,
    prompts: mpsc::UnboundedReceiver<Value>,
    conversations: Arc<AgentConversationRegistry>,
    conversation: mpsc::UnboundedSender<Value>,
) {
    let saved = match tools.history.read_agent_session_id(&agent_id) {
        Ok(saved) => saved,
        Err(error) => {
            tracing::error!(%error, agent_id, "the agent's last session id could not be read");
            None
        }
    };
    let mut saved_session_id = saved.clone();
    let resume = find_resumable_session(saved, &tools.workspace_root, &tools.agent_environment);
    let tasks = Arc::new(TaskRegistry::default());
    let writer = tools.writers.get(&agent_id);
    let denial = ToolDenial {
        events: tools.events.clone(),
        tasks: tasks.clone(),
        lead_id: agent_id.clone(),
    };
    let host: Arc<dyn ClaudeHost> = match writer {
        Some(writer) => Arc::new(WriterApproval {
            workspace_root: tools.workspace_root.clone(),
            writer: writer.clone(),
            denial,
        }),
        None => Arc::new(denial),
    };
    let options = build_session_options(
        &tools.workspace_root,
        &tools.agent_environment,
        resume,
        build_agent_role(&agent_id, writer),
    );
    let stage = SessionStage {
        lead: SessionLead {
            actor_id: agent_id.clone(),
            conversation_id: Some(agent_id.clone()),
        },
        tasks,
        floor_plan: tools.floor_plan.clone(),
        events: tools.events.clone(),
    };
    let remember = |session_id: &str| {
        if saved_session_id.as_deref() == Some(session_id) {
            return;
        }
        saved_session_id = Some(session_id.to_owned());
        if let Err(error) = tools.history.write_agent_session_id(&agent_id, session_id) {
            tracing::error!(%error, agent_id, "the agent's session id could not be saved");
        }
    };
    let outcome = match tools.claude.start(options, host).await {
        Ok(connection) => drive_session(connection, prompts, &stage, remember).await,
        Err(error) => Err(error),
    };
    conversations.forget(&agent_id, &conversation);
    let Err(error) = outcome else {
        return;
    };
    tracing::error!(%error, agent_id, "an agent's own session stopped");
    let session_id = saved_session_id.unwrap_or_else(|| agent_id.clone());
    tools.events.publish(OfficeEvent::WorkFinished {
        actor_id: agent_id,
        task_id: session_id.clone(),
        status: WorkFinishedStatus::Failed,
        summary: String::new(),
        usage: None,
        session_id: Some(session_id),
    });
}
