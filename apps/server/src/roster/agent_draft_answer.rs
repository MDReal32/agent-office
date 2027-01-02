use serde::{Deserialize, Serialize};

use super::agent_draft::AgentDraft;
use super::roster_agent::RosterAgent;
use crate::validation::require_filled::require_filled;
use crate::validation::validate::Validate;

/// Claude's whole agent after the person's newest message, and its reply to them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgentDraftAnswer {
    pub reply: String,
    pub room_id: Option<String>,
    pub agent: RosterAgent,
}

impl AgentDraftAnswer {
    pub fn draft(&self) -> AgentDraft {
        AgentDraft {
            room_id: self.room_id.clone(),
            agent: self.agent.clone(),
        }
    }
}

impl Validate for AgentDraftAnswer {
    fn validate(&self) -> Result<(), String> {
        require_filled("reply", self.reply.trim())?;

        self.draft().validate()
    }
}
