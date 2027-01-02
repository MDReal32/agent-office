use serde::{Deserialize, Serialize};

/// The message in a project's channel that shows how far a task is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskCard {
    pub channel_id: String,
    pub message_id: String,
    /// The answer to the owner it was at first, or None for one that only shows the task.
    pub answer: Option<String>,
    /// What it says now.
    pub shown: String,
    pub edited_at: i64,
}
