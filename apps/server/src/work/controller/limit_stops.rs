use serde::Serialize;

use super::full_hours_view::FullHoursView;
use super::limit_stop::LimitStop;
use crate::work::usage::usage_watch_service::UsageWatchService;

/// Where the office stops in each of the plan's windows, and the hours in which the five-hour one may be used up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LimitStops {
    pub five_hour: LimitStop,
    pub weekly: LimitStop,
    pub full_hours: FullHoursView,
}

impl LimitStops {
    pub fn read(usage: &UsageWatchService) -> Self {
        let now = usage.set_thresholds();
        let chosen = usage.chosen_stops();
        let at = usage.clock.now();

        Self {
            five_hour: LimitStop::new(now.five_hour, usage.thresholds, chosen.five_hour, at),
            weekly: LimitStop::new(now.weekly, usage.thresholds, chosen.weekly, at),
            full_hours: FullHoursView {
                hours: usage.full_hours(),
                are_on: usage.are_full_hours_on(),
                time_zone: usage.time_zone.clone(),
            },
        }
    }
}
