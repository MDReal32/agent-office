use serde::{Deserialize, Serialize};

/// The task as the project's task platform keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformTask {
    pub id: String,
    pub url: String,
}
