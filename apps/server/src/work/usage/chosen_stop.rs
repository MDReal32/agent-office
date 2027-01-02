use serde::{Deserialize, Serialize};

use super::stop_hold::StopHold;

/// From how many percent of a window the office starts nothing new, as the owner chose it, and until
/// when that holds, None for as long as they don't change it, or while the reset it waits for isn't known.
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

    /// The stop with its end, once the reset of the window it waits for is known.
    pub fn ending_at_reset(self, resets_at: Option<i64>) -> Self {
        if self.hold != Some(StopHold::NextReset) || self.until.is_some() {
            return self;
        }

        Self {
            until: resets_at,
            ..self
        }
    }

    /// How long the owner chose it for, or for a stop that doesn't say it, the shortest choice that lasts as long.
    pub fn chosen_hold(&self, now: i64) -> StopHold {
        self.hold.unwrap_or_else(|| StopHold::reaching(self.until, now))
    }
}

#[cfg(test)]
mod tests {
    use super::ChosenStop;
    use crate::work::usage::stop_hold::StopHold;

    #[test]
    fn takes_the_first_reset_it_hears_of_and_keeps_it() {
        let waiting = ChosenStop {
            stop_at: 100,
            until: None,
            hold: Some(StopHold::NextReset),
        };
        assert!(waiting.holds(i64::MAX));
        assert_eq!(waiting.ending_at_reset(None), waiting);

        let ending = waiting.ending_at_reset(Some(50));
        assert_eq!(ending.until, Some(50));
        assert_eq!(ending.ending_at_reset(Some(90)), ending);

        let lasting = ChosenStop {
            hold: Some(StopHold::Always),
            ..waiting
        };
        assert_eq!(lasting.ending_at_reset(Some(50)), lasting);
    }
}
