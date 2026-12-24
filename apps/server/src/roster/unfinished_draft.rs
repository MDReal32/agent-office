use serde::{Deserialize, Serialize};

use super::constants::UNFINISHED_NAME_MAX_LENGTH;
use super::unfinished_agent::UnfinishedAgent;
use crate::validation::require_at_most::require_at_most;
use crate::validation::validate::Validate;

/// The agent so far, as the page's form holds it, with the room it would sit in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UnfinishedDraft {
    pub room_id: Option<String>,
    pub agent: UnfinishedAgent,
}

impl Validate for UnfinishedDraft {
    fn validate(&self) -> Result<(), String> {
        if let Some(room_id) = &self.room_id {
            require_at_most("roomId", room_id, UNFINISHED_NAME_MAX_LENGTH)?;
        }

        self.agent.validate()
    }
}
