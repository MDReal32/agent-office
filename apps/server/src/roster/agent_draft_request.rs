use serde::Deserialize;

use super::agent_draft_author::AgentDraftAuthor;
use super::agent_draft_message::AgentDraftMessage;
use super::constants::AGENT_DRAFT_MAX_MESSAGES;
use super::is_roster_id::is_roster_id;
use super::unfinished_draft::UnfinishedDraft;
use crate::validation::validate::Validate;

/// The conversation so far, ending with the person's newest message, and the agent as the form holds
/// it now, None before the first draft. `editing` is the id of the saved agent being changed, None
/// for a new one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentDraftRequest {
    pub messages: Vec<AgentDraftMessage>,
    pub current: Option<UnfinishedDraft>,
    pub editing: Option<String>,
}

impl Validate for AgentDraftRequest {
    fn validate(&self) -> Result<(), String> {
        if self.messages.is_empty() || self.messages.len() > AGENT_DRAFT_MAX_MESSAGES {
            return Err(format!("messages: must be 1 to {AGENT_DRAFT_MAX_MESSAGES}"));
        }
        for (index, message) in self.messages.iter().enumerate() {
            message
                .validate()
                .map_err(|problem| format!("messages[{index}].{problem}"))?;
        }
        if self
            .messages
            .last()
            .is_none_or(|message| message.author != AgentDraftAuthor::Founder)
        {
            return Err("messages: the last message must be the founder's".to_owned());
        }
        if self.editing.as_deref().is_some_and(|agent_id| !is_roster_id(agent_id)) {
            return Err("editing: must be the id of a saved agent".to_owned());
        }

        self.current.as_ref().map_or(Ok(()), |current| {
            current.validate().map_err(|problem| format!("current.{problem}"))
        })
    }
}
