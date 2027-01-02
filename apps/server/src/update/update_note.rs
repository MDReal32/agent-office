use serde::{Deserialize, Serialize};

/// What the office that is replaced leaves for the one that opens next.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateNote {
    pub commit: String,
    pub features: Vec<String>,
    /// Whether the new version didn't open, so the one before is back.
    pub has_failed: bool,
}
