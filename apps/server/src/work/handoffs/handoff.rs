use serde::{Deserialize, Serialize};

use super::handoff_ending::HandoffEnding;
use crate::work::tasks::step_note::StepNote;
use crate::work::tasks::task_phase::TaskPhase;

/// What one run left for the next.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Handoff {
    pub id: i64,
    pub phase: TaskPhase,
    pub ending: HandoffEnding,
    pub note: StepNote,
    /// What the run was told to put right.
    #[serde(default)]
    pub feedback: Vec<String>,
    /// The commit that holds all the run's folder held when it was stopped.
    #[serde(default)]
    pub commit: Option<String>,
    pub written_at: i64,
}
