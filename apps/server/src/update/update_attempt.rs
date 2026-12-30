use serde::{Deserialize, Serialize};

/// How often the office tried to become the version of a commit, and when it may try again.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateAttempt {
    pub commit: String,
    pub tries: u32,
    pub retry_at: i64,
}
