use jiff::Timestamp;
use serde::Serialize;

use crate::work::usage::chosen_stop::ChosenStop;
use crate::work::usage::stop_hold::StopHold;
use crate::workspace::usage_thresholds::UsageThresholds;

/// From how many percent of one window the office starts nothing new and pauses, what the stop usually
/// is, and whether, for how long and until when the owner chose another.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LimitStop {
    pub stop_at: u8,
    pub pause_at: u8,
    pub usual_stop_at: u8,
    pub is_chosen: bool,
    pub until: Option<String>,
    pub hold: Option<StopHold>,
}

impl LimitStop {
    pub fn new(now: UsageThresholds, usual: UsageThresholds, chosen: Option<ChosenStop>, at: i64) -> Self {
        Self {
            stop_at: now.no_new_tasks_from,
            pause_at: now.pause_from,
            usual_stop_at: usual.no_new_tasks_from,
            is_chosen: chosen.is_some(),
            until: chosen
                .and_then(|stop| stop.until)
                .and_then(|until| Timestamp::from_second(until).ok())
                .map(|until| until.to_string()),
            hold: chosen.map(|stop| stop.chosen_hold(at)),
        }
    }
}
