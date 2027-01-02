use serde::Deserialize;

use super::check_text::check_text;
use super::idea_verdict::IdeaVerdict;
use crate::validation::validate::Validate;

/// What the owner decided about an idea, said to the coordinator.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerdictInput {
    pub id: i64,
    pub verdict: IdeaVerdict,
    #[serde(default)]
    pub reason: Option<String>,
}

impl Validate for VerdictInput {
    fn validate(&self) -> Result<(), String> {
        self.reason.as_deref().map_or(Ok(()), check_text)
    }
}
