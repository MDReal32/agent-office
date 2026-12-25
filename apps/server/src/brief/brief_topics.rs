use serde::Deserialize;

use super::constants::BRIEF_MAX_TOPICS;
use crate::validation::require_filled::require_filled;
use crate::validation::validate::Validate;

/// What to look up outside the workspace. The session that looks it up sees nothing else, so each
/// topic holds only what the company tells the public anyway.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BriefTopics {
    pub topics: Vec<String>,
}

impl Validate for BriefTopics {
    fn validate(&self) -> Result<(), String> {
        if self.topics.is_empty() || self.topics.len() > BRIEF_MAX_TOPICS {
            return Err(format!("topics: must be 1 to {BRIEF_MAX_TOPICS}"));
        }

        self.topics
            .iter()
            .try_for_each(|topic| require_filled("topics", topic.trim()))
    }
}
