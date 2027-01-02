use std::path::PathBuf;

use crate::work::handoffs::handoff_ending::HandoffEnding;
use crate::work::tasks::step_note::StepNote;

/// A run that ended before its step was done.
#[derive(Debug)]
pub struct Interruption {
    pub clone: Option<PathBuf>,
    pub ending: HandoffEnding,
    pub note: Option<StepNote>,
    /// Whether an agent had begun, so there is something to hand over.
    pub has_begun: bool,
    pub waits_for_question: Option<i64>,
}
