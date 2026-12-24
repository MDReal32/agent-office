use serde::{Deserialize, Serialize};

/// A pull request on the workspace's GitHub repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PullRequestLink {
    pub number: u32,
    pub url: String,
}
