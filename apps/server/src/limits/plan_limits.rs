use serde::Serialize;

use super::plan_limit_window::PlanLimitWindow;

/// The plan's 5-hour and weekly usage windows. The default is unavailable: plan limits don't apply,
/// such as for an API key, or can't be read.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanLimits {
    pub available: bool,
    pub five_hour: Option<PlanLimitWindow>,
    pub weekly: Option<PlanLimitWindow>,
}
