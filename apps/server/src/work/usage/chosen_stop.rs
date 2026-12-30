use serde::{Deserialize, Serialize};

use super::stop_hold::StopHold;

/// From how many percent of a window the office starts nothing new, as the owner chose it, and until
/// when that holds, None for as long as they don't change it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChosenStop {
    pub stop_at: u8,
    pub until: Option<i64>,
    /// How long the owner chose it for, None in a stop chosen before the office kept that.
    #[serde(default)]
    pub hold: Option<StopHold>,
}

impl ChosenStop {
    pub fn holds(&self, now: i64) -> bool {
        self.until.is_none_or(|until| now < until)
    }

    /// How long the owner chose it for, or for a stop that doesn't say it, the shortest choice that lasts as long.
    pub fn chosen_hold(&self, now: i64) -> StopHold {
        self.hold.unwrap_or_else(|| StopHold::reaching(self.until, now))
    }
}
