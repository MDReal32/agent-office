use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TaskState {
    Waiting,
    Running,
    /// Its step was stopped before it ended, and goes on where it was.
    Interrupted,
    Done,
    Parked,
    Cancelled,
}

impl TaskState {
    pub fn is_over(self) -> bool {
        matches!(self, Self::Done | Self::Parked | Self::Cancelled)
    }
}
