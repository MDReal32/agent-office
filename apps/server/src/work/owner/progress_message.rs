use serde::{Deserialize, Serialize};

/// A sent message that shows how far the features it took on are.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgressMessage {
    pub message_id: String,
    /// What it said when it was sent.
    pub text: String,
    /// What it says now.
    pub shown: String,
    pub feature_ids: Vec<i64>,
    pub edited_at: i64,
}
