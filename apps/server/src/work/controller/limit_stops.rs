use serde::Serialize;

use super::limit_stop::LimitStop;
use crate::work::usage::usage_watch_service::UsageWatchService;

/// Where the office stops in each of the plan's windows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LimitStops {
    pub five_hour: LimitStop,
    pub weekly: LimitStop,
}

impl LimitStops {
    pub fn read(usage: &UsageWatchService) -> Self {
        let now = usage.window_thresholds();
        let chosen = usage.chosen_stops();

        Self {
            five_hour: LimitStop::new(now.five_hour, usage.thresholds, chosen.five_hour),
            weekly: LimitStop::new(now.weekly, usage.thresholds, chosen.weekly),
        }
    }
}
