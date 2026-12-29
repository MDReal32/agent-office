use serde::Serialize;

/// How far the repository the owner is asked about has come.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum ConnectionState {
    /// The owner hasn't said yet whether it is the right one.
    Asked,
    Connecting,
    Failed {
        problem: String,
    },
}
