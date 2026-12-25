use super::allowance::Allowance;
use super::constants::READING_MAX_AGE;
use super::usage_state::UsageState;
use crate::workspace::usage_thresholds::UsageThresholds;

/// The fuller of the two windows decides. One that isn't known counts as neither empty nor full:
/// nothing starts, unless the other alone already stops the work.
pub fn decide_allowance(usage: &UsageState, now: i64, thresholds: UsageThresholds) -> Allowance {
    if usage.limited_until.is_some_and(|until| now < until) {
        return Allowance::Pause;
    }
    let current = |window: Option<super::window_level::WindowLevel>| {
        window.filter(|window| window.is_current(now, READING_MAX_AGE))
    };
    let windows = [current(usage.five_hour), current(usage.weekly)];
    let highest = windows
        .iter()
        .flatten()
        .map(|window| window.used)
        .fold(None, |highest, used| {
            Some(highest.map_or(used, |highest: f64| highest.max(used)))
        });
    let reaches = |threshold: u8| highest.is_some_and(|used| used >= f64::from(threshold));
    if reaches(thresholds.pause_from) {
        return Allowance::Pause;
    }
    if reaches(thresholds.no_new_tasks_from) {
        return Allowance::NoNewTasks;
    }
    if highest.is_none()
        && usage
            .no_windows_read_at
            .is_some_and(|read_at| now - read_at <= READING_MAX_AGE)
    {
        return Allowance::Normal;
    }
    if windows.iter().any(Option::is_none) {
        return Allowance::Unknown;
    }
    if reaches(thresholds.few_agents_from) {
        return Allowance::FewAgents;
    }

    Allowance::Normal
}

#[cfg(test)]
mod tests {
    use super::decide_allowance;
    use crate::work::usage::allowance::Allowance;
    use crate::work::usage::constants::READING_MAX_AGE;
    use crate::work::usage::usage_state::UsageState;
    use crate::work::usage::window_level::WindowLevel;
    use crate::workspace::usage_thresholds::UsageThresholds;

    const NOW: i64 = 1_798_000_000;

    fn level(used: f64) -> Option<WindowLevel> {
        Some(WindowLevel {
            used,
            resets_at: Some(NOW + 3600),
            read_at: NOW,
        })
    }

    fn decide(usage: &UsageState, now: i64) -> Allowance {
        decide_allowance(usage, now, UsageThresholds::default())
    }

    #[test]
    fn lets_the_fuller_window_decide() {
        for (five_hour, weekly, expected) in [
            (0.0, 69.9, Allowance::Normal),
            (70.0, 0.0, Allowance::FewAgents),
            (79.9, 10.0, Allowance::FewAgents),
            (0.0, 80.0, Allowance::NoNewTasks),
            (84.9, 80.0, Allowance::NoNewTasks),
            (85.0, 0.0, Allowance::Pause),
            (10.0, 100.0, Allowance::Pause),
        ] {
            let usage = UsageState {
                five_hour: level(five_hour),
                weekly: level(weekly),
                ..UsageState::default()
            };
            assert_eq!(decide(&usage, NOW), expected, "{five_hour} and {weekly}");
        }
    }

    #[test]
    fn never_takes_a_missing_an_old_or_a_past_window_for_an_empty_one() {
        assert_eq!(decide(&UsageState::default(), NOW), Allowance::Unknown);
        let half_known = UsageState {
            weekly: level(10.0),
            ..UsageState::default()
        };
        assert_eq!(decide(&half_known, NOW), Allowance::Unknown);
        let known = UsageState {
            five_hour: level(10.0),
            ..half_known
        };
        assert_eq!(decide(&known, NOW + READING_MAX_AGE), Allowance::Normal);
        assert_eq!(decide(&known, NOW + READING_MAX_AGE + 1), Allowance::Unknown);
        let reset = UsageState {
            five_hour: Some(WindowLevel {
                used: 90.0,
                resets_at: Some(NOW),
                read_at: NOW,
            }),
            ..known
        };
        assert_eq!(decide(&reset, NOW), Allowance::Unknown);
    }

    #[test]
    fn stops_on_the_one_window_it_knows() {
        let usage = UsageState {
            weekly: level(80.0),
            ..UsageState::default()
        };

        assert_eq!(decide(&usage, NOW), Allowance::NoNewTasks);
    }

    #[test]
    fn works_without_windows_until_claude_refuses() {
        let usage = UsageState {
            no_windows_read_at: Some(NOW),
            ..UsageState::default()
        };
        assert_eq!(decide(&usage, NOW), Allowance::Normal);

        let limited = UsageState {
            limited_until: Some(NOW + 60),
            ..usage
        };
        assert_eq!(decide(&limited, NOW), Allowance::Pause);
        assert_eq!(decide(&limited, NOW + 60), Allowance::Normal);
    }
}
