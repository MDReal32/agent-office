use serde::{Deserialize, Serialize};

/// The release pull request of a project, and the commit it was last moved to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseRecord {
    pub pull_request_url: String,
    pub commit: String,
}
