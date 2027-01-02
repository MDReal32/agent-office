use super::apply_chosen_stop::apply_chosen_stop;
use super::chosen_stops::ChosenStops;
use crate::workspace::usage_thresholds::UsageThresholds;

/// What counts for each of the plan's windows now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowThresholds {
    pub five_hour: UsageThresholds,
    pub weekly: UsageThresholds,
}

impl WindowThresholds {
    /// The `usual` ones, but for the windows whose chosen stop still holds.
    pub fn at(now: i64, usual: UsageThresholds, chosen: &ChosenStops) -> Self {
        let of = |stop: Option<super::chosen_stop::ChosenStop>| {
            stop.filter(|stop| stop.holds(now))
                .map_or(usual, |stop| apply_chosen_stop(usual, stop.stop_at))
        };

        Self {
            five_hour: of(chosen.five_hour),
            weekly: of(chosen.weekly),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::WindowThresholds;
    use crate::work::usage::chosen_stop::ChosenStop;
    use crate::work::usage::chosen_stops::ChosenStops;
    use crate::workspace::usage_thresholds::UsageThresholds;

    #[test]
    fn goes_back_to_the_usual_once_a_chosen_stop_ends() {
        let usual = UsageThresholds::default();
        let chosen = ChosenStops {
            five_hour: None,
            weekly: Some(ChosenStop {
                stop_at: 90,
                until: Some(100),
                hold: None,
            }),
        };

        let before = WindowThresholds::at(99, usual, &chosen);
        assert_eq!((before.five_hour, before.weekly.no_new_tasks_from), (usual, 90));
        assert_eq!(WindowThresholds::at(100, usual, &chosen).weekly, usual);
    }
}
