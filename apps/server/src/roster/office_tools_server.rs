use std::sync::Arc;

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use serde_json::Value;
use uuid::Uuid;

use super::agent_files_service::AgentFilesService;
use super::agent_proposal::AgentProposal;
use super::agent_proposal_input::AgentProposalInput;
use super::agent_proposal_schema::agent_proposal_schema;
use super::constants::{
    AGENT_CHANGE_PROPOSED_ANSWER, AGENT_PROPOSED_ANSWER, OFFICE_TOOLS_SERVER, PROPOSE_AGENT_DESCRIPTION,
    PROPOSE_AGENT_TOOL,
};
use super::office_rooms_service::OfficeRoomsService;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::mcp::mcp_server::McpServer;
use crate::mcp::mcp_tool::McpTool;
use crate::mcp::mcp_tool_result::McpToolResult;
use crate::validation::read_checked::read_checked;

/// The tools the office gives one of its agents' sessions, `proposed_by` being whose session it is.
/// `propose_agent` saves nothing: it opens the agent in the editor on the page, a
/// new one for everyone and a change to a saved one for the superadmin.
#[derive(Debug, Clone)]
pub struct OfficeToolsServer {
    pub proposed_by: String,
    pub events: Arc<OfficeEventBus>,
    pub agent_files: Arc<AgentFilesService>,
    pub rooms: Arc<OfficeRoomsService>,
}

impl OfficeToolsServer {
    fn propose(&self, arguments: Value) -> Result<AgentProposal, String> {
        let input: AgentProposalInput = read_checked(arguments)?;
        if let Some(changing) = &input.changing {
            let agents = self.agent_files.list().map_err(|error| error.message)?;
            if !agents.iter().any(|agent| agent.id == *changing) {
                return Err(format!("The office has no agent called {changing} to change."));
            }
        } else {
            self.agent_files
                .check_new_id(&input.agent.id)
                .map_err(|error| error.message)?;
        }
        let rooms = self.rooms.list().map_err(|error| error.message)?;

        Ok(AgentProposal {
            id: Uuid::new_v4().to_string(),
            proposed_by: self.proposed_by.clone(),
            draft: input.draft().settled(&rooms),
            note: input.note,
            existing: input.changing,
        })
    }

    fn answer(&self, name: &str, arguments: Value) -> McpToolResult {
        if name != PROPOSE_AGENT_TOOL {
            return McpToolResult::failed(format!("The office has no tool called {name}."));
        }

        match self.propose(arguments) {
            Ok(proposal) => {
                let answer = if proposal.existing.is_some() {
                    AGENT_CHANGE_PROPOSED_ANSWER
                } else {
                    AGENT_PROPOSED_ANSWER
                };
                self.events.publish(OfficeEvent::AgentProposed { proposal });
                McpToolResult::done(answer)
            }
            Err(problem) => McpToolResult::failed(problem),
        }
    }
}

impl McpServer for OfficeToolsServer {
    fn name(&self) -> &str {
        OFFICE_TOOLS_SERVER
    }

    fn tools(&self) -> Vec<McpTool> {
        vec![McpTool {
            name: PROPOSE_AGENT_TOOL.to_owned(),
            description: PROPOSE_AGENT_DESCRIPTION.to_owned(),
            input_schema: agent_proposal_schema(),
        }]
    }

    fn call_tool<'a>(&'a self, name: &'a str, arguments: Value) -> BoxFuture<'a, McpToolResult> {
        async move { self.answer(name, arguments) }.boxed()
    }
}
