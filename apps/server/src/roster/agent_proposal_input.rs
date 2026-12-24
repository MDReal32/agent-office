use serde::Deserialize;

use super::agent_draft::AgentDraft;
use super::constants::AGENT_DRAFT_MESSAGE_MAX_LENGTH;
use super::is_roster_id::is_roster_id;
use super::roster_agent::RosterAgent;
use crate::validation::require_at_most::require_at_most;
use crate::validation::validate::Validate;

/// What an agent gives the office's `propose_agent` tool. `changing` is the id of the saved agent it
/// changes, None for a new one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgentProposalInput {
    pub room_id: Option<String>,
    pub changing: Option<String>,
    #[serde(default)]
    pub note: String,
    pub agent: RosterAgent,
}

impl AgentProposalInput {
    /// The proposed agent and its room. A changed agent keeps its id.
    pub fn draft(&self) -> AgentDraft {
        let id = self.changing.clone().unwrap_or_else(|| self.agent.id.clone());

        AgentDraft {
            room_id: self.room_id.clone(),
            agent: RosterAgent::with_changes(id, self.agent.changes()),
        }
    }
}

impl Validate for AgentProposalInput {
    fn validate(&self) -> Result<(), String> {
        if self.changing.as_deref().is_some_and(|agent_id| !is_roster_id(agent_id)) {
            return Err("changing: must be the id of a saved agent".to_owned());
        }
        require_at_most("note", &self.note, AGENT_DRAFT_MESSAGE_MAX_LENGTH)?;

        self.draft().validate()
    }
}
