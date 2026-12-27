use serde::Deserialize;

use super::work_change::WorkChange;
use crate::validation::validate::Validate;

/// A change to one feature, to a project without an id, or to the whole office without either.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeInput {
    pub change: WorkChange,
    #[serde(default)]
    pub id: Option<i64>,
    #[serde(default)]
    pub project: Option<String>,
}

impl Validate for ChangeInput {
    fn validate(&self) -> Result<(), String> {
        Ok(())
    }
}
