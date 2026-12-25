use super::usage_state::UsageState;
use crate::workspace::usage_thresholds::UsageThresholds;

/// When work may start again, as far as the plan says: once every window that stops it has started
/// anew.
pub fn find_resume_time(usage: &UsageState, now: i64, thresholds: UsageThresholds) -> Option<i64> {
    [usage.five_hour, usage.weekly]
        .into_iter()
        .flatten()
        .filter(|window| window.used >= f64::from(thresholds.no_new_tasks_from))
        .filter_map(|window| window.resets_at)
        .chain(usage.limited_until)
        .filter(|&time| time > now)
        .max()
}

#[cfg(test)]
mod tests {
    use super::find_resume_time;
    use crate::work::usage::usage_state::UsageState;
    use crate::work::usage::window_level::WindowLevel;
    use crate::workspace::usage_thresholds::UsageThresholds;

    #[test]
    fn waits_for_every_window_that_stops_the_work() {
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
        assert_eq!(find_resume_time(&usage, 0, UsageThresholds::default()), Some(100));

        usage.weekly = level(81.0, 900);
        assert_eq!(find_resume_time(&usage, 0, UsageThresholds::default()), Some(900));
        assert_eq!(find_resume_time(&usage, 900, UsageThresholds::default()), None);
    }
}
