use serde::Serialize;

use super::connection_state::ConnectionState;

/// A repository that waits for the owner's yes on the page, `RepositoryConnection` in `@agent-office/api`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Connection {
    pub id: String,
    /// Whose it is on GitHub and what it is called there, as `owner/name`.
    pub github: String,
    /// What the office is going to call it.
    pub name: String,
    pub address: String,
    pub description: Option<String>,
    pub is_private: bool,
    pub branch: String,
    pub pushed_at: Option<String>,
    #[serde(flatten)]
    pub state: ConnectionState,
}

impl Connection {
    /// Where git clones it from, which the home writes down for everyone who clones it.
    pub fn clone_address(&self) -> String {
        format!("{}.git", self.address)
    }
}
