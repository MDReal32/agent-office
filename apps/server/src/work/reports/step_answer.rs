use serde::Deserialize;
use serde_json::Value;

use super::step_outcome::StepOutcome;
use crate::work::tasks::step_note::StepNote;

/// The answer every step ends with: how it went, a note for whoever goes on, and the report its kind
/// of agent gives.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StepAnswer {
    pub outcome: StepOutcome,
    #[serde(default)]
    pub note: StepNote,
    #[serde(default)]
    pub report: Value,
}
