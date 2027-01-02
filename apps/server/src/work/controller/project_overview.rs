use serde::Serialize;

use crate::work::preparation::preparation_overview::PreparationOverview;
use crate::work::projects::project_state::ProjectState;

/// One project as the page shows it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectOverview {
    pub name: String,
    pub state: ProjectState,
    /// Whether the owner put it before the others.
    pub is_first: bool,
    /// Its part of all the office's own work used in the last seven days, in percent. Without any use
    /// there is none.
    pub usage_share: Option<f64>,
    pub preparation: PreparationOverview,
}
