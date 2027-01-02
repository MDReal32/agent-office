use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IdeaState {
    Open,
    Approved,
    Rejected,
    /// The owner deleted its post.
    Dropped,
}

impl IdeaState {
    pub fn name(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Dropped => "deleted by the owner",
        }
    }
}
