use serde::{Deserialize, Serialize};

/// What the owner answered about a server another office uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ServerChoice {
    /// This office takes the server over from the other one.
    ContinueHere,
    /// The office leaves the server alone, and the owner gives it another one.
    NewServer,
    /// The office stays off the server and talks in its own chat only.
    NotThisServer,
}
