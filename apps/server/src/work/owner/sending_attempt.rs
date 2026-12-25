use serde::{Deserialize, Serialize};

/// The notes a message was made of when it was first sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendingAttempt {
    pub note_ids: Vec<i64>,
    pub started_at: i64,
}
