use serde::{Deserialize, Serialize};

/// How the run that left a handoff ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HandoffEnding {
    Finished,
    /// The office told the agent to save, or stopped it.
    Saved,
    /// The run was as long as a run may be.
    TimeUp,
    Waiting,
    Failed,
}

impl HandoffEnding {
    pub fn describe(self) -> &'static str {
        match self {
            Self::Finished => "finished",
            Self::Saved => "stopped by the office",
            Self::TimeUp => "its time was up",
            Self::Waiting => "waited for an answer",
            Self::Failed => "failed",
        }
    }
}
