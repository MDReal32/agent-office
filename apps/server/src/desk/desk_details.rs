use serde::Serialize;

use crate::claude::effort_level::EffortLevel;
use crate::roster::roster_agent::RosterAgent;
use crate::work::controller::feature_overview::FeatureOverview;

/// What the page tells of whoever sits at a desk beside what it sees them do. Each part is None where the
/// office doesn't know it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeskDetails {
    pub about: Option<String>,
    pub model: Option<String>,
    pub backup_model: Option<String>,
    /// The model that answers them right now, by its full name, None while they rest.
    pub running_model: Option<String>,
    pub effort: Option<EffortLevel>,
    /// The only tools they may use, empty for all of them.
    pub tools: Option<Vec<String>>,
    /// When they last began or ended their work, since the office opened.
    pub since: Option<String>,
    /// What isn't over yet of what a coordinator coordinates.
    pub features: Option<Vec<FeatureOverview>>,
}

impl From<RosterAgent> for DeskDetails {
    fn from(agent: RosterAgent) -> Self {
        Self {
            about: Some(agent.description).filter(|text| !text.trim().is_empty()),
            model: agent.model,
            backup_model: agent.backup_model,
            effort: agent.effort,
            tools: Some(agent.tools),
            ..Self::default()
        }
    }
}
