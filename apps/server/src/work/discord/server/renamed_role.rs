use serde::{Deserialize, Serialize};

/// A colleague's role that a clean gave the name its colleague has today.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenamedRole {
    pub old_name: String,
    pub new_name: String,
}
