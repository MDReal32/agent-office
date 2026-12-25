use serde::Deserialize;

use super::work_change::WorkChange;
use crate::validation::validate::Validate;

/// A change to one feature, or to the whole office without an id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeInput {
    pub change: WorkChange,
    #[serde(default)]
    pub id: Option<i64>,
}

impl Validate for ChangeInput {
    fn validate(&self) -> Result<(), String> {
        Ok(())
    }
}
