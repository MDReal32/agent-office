use serde::Deserialize;

use super::check_text::check_text;
use crate::validation::validate::Validate;

/// A task or a rule for a project, which may be left open.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskInput {
    #[serde(default)]
    pub project: Option<String>,
    pub text: String,
}

impl Validate for TaskInput {
    fn validate(&self) -> Result<(), String> {
        check_text(&self.text)
    }
}
