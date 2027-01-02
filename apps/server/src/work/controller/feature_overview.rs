use serde::Serialize;

use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;

/// One feature as the page shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeatureOverview {
    pub id: i64,
    pub project: String,
    pub title: String,
    pub plan_line: String,
    pub state: FeatureState,
    pub reason: Option<String>,
}

impl From<Feature> for FeatureOverview {
    fn from(feature: Feature) -> Self {
        Self {
            id: feature.id,
            project: feature.project,
            title: feature.title,
            plan_line: feature.plan_line,
            state: feature.state,
            reason: feature.reason,
        }
    }
}
