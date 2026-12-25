use serde_json::Value;

use crate::work::tasks::step_note::StepNote;

#[derive(Debug, Clone, PartialEq)]
pub enum StepEnding {
    Finished(Value),
    /// The agent saved, or was stopped without a word and then has no note.
    Saved(Option<StepNote>),
    /// The agent couldn't do it.
    Failed(String),
    /// Claude can't be used now, which is no fault of the task.
    Unavailable(String),
    LimitReached,
}
