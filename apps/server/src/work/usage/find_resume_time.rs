use super::constants::HIGHEST_STOP;
use super::usage_state::UsageState;
use super::window_level::WindowLevel;
use super::window_thresholds::WindowThresholds;

/// When work may start again, as far as the plan says: once every window that stops it has started
/// anew. A five-hour window that isn't used up may be used again as soon as the hours for that begin.
pub fn find_resume_time(
    usage: &UsageState,
    now: i64,
    thresholds: WindowThresholds,
    full_hours_from: Option<i64>,
) -> Option<i64> {
    let five_hour = usage.five_hour.map(|window| WindowLevel {
        resets_at: match full_hours_from {
            Some(from) if window.used < f64::from(HIGHEST_STOP) => {
                Some(window.resets_at.map_or(from, |resets_at| resets_at.min(from)))
            }
            _ => window.resets_at,
        },
        ..window
    });

    [(five_hour, thresholds.five_hour), (usage.weekly, thresholds.weekly)]
        .into_iter()
        .filter_map(|(window, thresholds)| {
            window.filter(|window| window.used >= f64::from(thresholds.no_new_tasks_from))
        })
        .filter_map(|window| window.resets_at)
        .chain(usage.limited_until)
        .filter(|&time| time > now)
        .max()
}

#[cfg(test)]
mod tests {
    use super::find_resume_time;
    use crate::work::usage::chosen_stops::ChosenStops;
    use crate::work::usage::usage_state::UsageState;
    use crate::work::usage::window_level::WindowLevel;
    use crate::work::usage::window_thresholds::WindowThresholds;
    use crate::workspace::usage_thresholds::UsageThresholds;

    #[test]
    fn waits_for_every_window_that_stops_the_work() {
        let usual = WindowThresholds::at(0, UsageThresholds::default(), &ChosenStops::default());
        let level = |used, resets_at| {
            Some(WindowLevel {
                used,
                resets_at: Some(resets_at),
                read_at: 0,
            })
        };
        let mut usage = UsageState {
            five_hour: level(90.0, 100),
            weekly: level(20.0, 900),
            ..UsageState::default()
        };
        assert_eq!(find_resume_time(&usage, 0, usual, None), Some(100));

        usage.weekly = level(81.0, 900);
        assert_eq!(find_resume_time(&usage, 0, usual, None), Some(900));
        assert_eq!(find_resume_time(&usage, 900, usual, None), None);
    }

    #[test]
    fn goes_on_with_the_full_hours_unless_the_window_is_used_up() {
        let usual = WindowThresholds::at(0, UsageThresholds::default(), &ChosenStops::default());
        let usage = |used| UsageState {
            five_hour: Some(WindowLevel {
                used,
                resets_at: Some(100),
                read_at: 0,
            }),
            ..UsageState::default()
        };

        assert_eq!(find_resume_time(&usage(90.0), 0, usual, Some(40)), Some(40));
        assert_eq!(find_resume_time(&usage(90.0), 0, usual, Some(400)), Some(100));
        assert_eq!(find_resume_time(&usage(100.0), 0, usual, Some(40)), Some(100));
    }
}
