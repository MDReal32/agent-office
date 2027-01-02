use serde::Serialize;

use super::disconnection_state::DisconnectionState;

/// A repository that leaves the office once the owner says yes on the page, `RepositoryDisconnection` in
/// `@agent-office/api`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Disconnection {
    pub id: String,
    /// What the office calls it.
    pub name: String,
    /// Whose it is on GitHub and what it is called there, as `owner/name`.
    pub github: String,
    pub address: String,
    pub unfinished_features: usize,
    /// How many of its agents are at work, which goes down while they save and stop.
    pub running_agents: usize,
    /// Where its folder is kept afterwards.
    pub folder: String,
    #[serde(flatten)]
    pub state: DisconnectionState,
}
