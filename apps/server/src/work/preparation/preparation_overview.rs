use serde::Serialize;

use super::preparation_state::PreparationState;

/// A project's preparation as the page shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PreparationOverview {
    pub state: PreparationState,
    pub note: String,
}
