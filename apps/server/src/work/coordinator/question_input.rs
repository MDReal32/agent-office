use serde::Deserialize;

use super::check_text::check_text;
use crate::validation::validate::Validate;

/// What the master coordinator wants to know from the coordinator of a repository.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestionInput {
    pub repository: String,
    pub text: String,
}

impl Validate for QuestionInput {
    fn validate(&self) -> Result<(), String> {
        check_text(&self.text)
    }
}
