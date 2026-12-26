use serde::Deserialize;

use super::check_word::check_word;
use crate::validation::validate::Validate;

/// How an agent closes its question.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecisionInput {
    pub decision: String,
    pub reason: String,
}

impl Validate for DecisionInput {
    fn validate(&self) -> Result<(), String> {
        check_word("decision", &self.decision)?;

        check_word("reason", &self.reason)
    }
}
