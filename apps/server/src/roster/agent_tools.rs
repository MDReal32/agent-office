use serde::Deserialize;

/// Claude Code lists an agent's tools as one comma-separated string; a YAML list is read as well.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum AgentTools {
    Listed(String),
    Sequence(Vec<String>),
}
