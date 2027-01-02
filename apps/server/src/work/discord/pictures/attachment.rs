use serde::{Deserialize, Serialize};

/// A file that came with a Discord message.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Attachment {
    pub filename: String,
    pub size: usize,
    pub url: String,
}
