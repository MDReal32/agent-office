use serde::Deserialize;

use super::check_text::check_text;
use crate::validation::validate::Validate;

/// The owner's answer to a question of the agents.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerInput {
    pub id: i64,
    pub text: String,
}

impl Validate for AnswerInput {
    fn validate(&self) -> Result<(), String> {
        check_text(&self.text)
    }
}
