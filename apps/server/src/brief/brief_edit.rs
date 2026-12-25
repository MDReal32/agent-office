use serde::Deserialize;

use super::constants::BRIEF_MAX_LENGTH;
use crate::validation::is_blank::is_blank;
use crate::validation::require_at_most::require_at_most;
use crate::validation::validate::Validate;

/// The brief's text as a founder wrote it, and the text they started from, None when there was none.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BriefEdit {
    pub text: String,
    pub replaces: Option<String>,
}

impl Validate for BriefEdit {
    fn validate(&self) -> Result<(), String> {
        if is_blank(&self.text) {
            return Err("text: must not be empty".to_owned());
        }

        require_at_most("text", &self.text, BRIEF_MAX_LENGTH)
    }
}
