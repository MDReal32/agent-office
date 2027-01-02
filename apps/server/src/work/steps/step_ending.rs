use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum StepEnding {
    Finished(Value),
    /// The agent saved, or was stopped without a word.
    Saved,
    /// The run was as long as a run may be, and the agent saved.
    TimeUp,
    /// The agent waits for the answer to its question.
    Waiting,
    /// The agent couldn't do it.
    Failed(String),
    /// Claude can't be used now, which is no fault of the task.
    Unavailable(String),
    LimitReached,
}
