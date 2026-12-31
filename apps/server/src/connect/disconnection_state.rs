use serde::Serialize;

/// How far the repository the owner asked to take out has come.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum DisconnectionState {
    /// The owner hasn't said yet whether it really leaves.
    Asked,
    /// Its agents save their work and stop. Until they have, the owner can call it off.
    Stopping,
    Disconnecting,
    Failed {
        problem: String,
    },
}

impl DisconnectionState {
    /// Whether the office works on it right now, so nothing else can be asked of it.
    pub fn is_under_way(&self) -> bool {
        matches!(self, Self::Stopping | Self::Disconnecting)
    }
}
