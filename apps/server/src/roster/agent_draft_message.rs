use serde::Deserialize;

use super::agent_draft_author::AgentDraftAuthor;
use super::constants::AGENT_DRAFT_MESSAGE_MAX_LENGTH;
use crate::validation::require_at_most::require_at_most;
use crate::validation::require_filled::require_filled;
use crate::validation::validate::Validate;

/// One message of the conversation in which a person and Claude shape an agent.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentDraftMessage {
    pub author: AgentDraftAuthor,
    pub text: String,
}

impl Validate for AgentDraftMessage {
    fn validate(&self) -> Result<(), String> {
        require_filled("text", self.text.trim())?;

        require_at_most("text", self.text.trim(), AGENT_DRAFT_MESSAGE_MAX_LENGTH)
    }
}
