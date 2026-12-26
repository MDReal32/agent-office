use serde::{Deserialize, Serialize};

/// What a message replies to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageReference {
    /// Missing when the reference is to something other than a message.
    #[serde(default)]
    pub message_id: Option<String>,
}
