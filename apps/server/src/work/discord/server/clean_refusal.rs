use serde::{Deserialize, Serialize};

/// Something in the server the clean left as it was, because Discord didn't take the change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanRefusal {
    pub name: String,
    /// What Discord answered.
    pub reason: String,
}
