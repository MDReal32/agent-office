use super::allowance::Allowance;
use super::constants::READING_MAX_AGE;
use super::usage_state::UsageState;
use super::window_thresholds::WindowThresholds;
use crate::workspace::usage_thresholds::UsageThresholds;

/// Each window counts by its own thresholds, and the stricter answer decides. One that isn't known counts
/// as neither empty nor full: nothing starts, unless the other alone already stops the work.
pub fn decide_allowance(usage: &UsageState, now: i64, thresholds: WindowThresholds) -> Allowance {
    if usage.limited_until.is_some_and(|until| now < until) {
        return Allowance::Pause;
    }
    let windows = [
        (usage.five_hour, thresholds.five_hour),
        (usage.weekly, thresholds.weekly),
    ]
    .map(|(window, thresholds)| {
        let current = window.filter(|window| window.is_current(now, READING_MAX_AGE));
        (current, thresholds)
    });
    let reaches = |threshold: fn(&UsageThresholds) -> u8| {
        windows
            .iter()
            .any(|(window, thresholds)| window.is_some_and(|window| window.used >= f64::from(threshold(thresholds))))
    };
    if reaches(|thresholds| thresholds.pause_from) {
        return Allowance::Pause;
    }
    if reaches(|thresholds| thresholds.no_new_tasks_from) {
        return Allowance::NoNewTasks;
    }
    if windows.iter().all(|(window, _)| window.is_none())
        && usage
            .no_windows_read_at
            .is_some_and(|read_at| now - read_at <= READING_MAX_AGE)
    {
        return Allowance::Normal;
    }
    if windows.iter().any(|(window, _)| window.is_none()) {
        return Allowance::Unknown;
    }
    if reaches(UsageThresholds::no_new_jobs_from) {
        return Allowance::NoNewJobs;
    }
    if reaches(|thresholds| thresholds.few_agents_from) {
        return Allowance::FewAgents;
    }

    Allowance::Normal
}

#[cfg(test)]
mod tests {
    use super::decide_allowance;
    use crate::work::usage::allowance::Allowance;
    use crate::work::usage::chosen_stop::ChosenStop;
    use crate::work::usage::chosen_stops::ChosenStops;
    use crate::work::usage::constants::READING_MAX_AGE;
    use crate::work::usage::usage_state::UsageState;
    use crate::work::usage::window_level::WindowLevel;
    use crate::work::usage::window_thresholds::WindowThresholds;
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
        decide_with(usage, now, &ChosenStops::default())
    }

    fn decide_with(usage: &UsageState, now: i64, chosen: &ChosenStops) -> Allowance {
        decide_allowance(
            usage,
            now,
            WindowThresholds::at(now, UsageThresholds::default(), chosen),
        )
    }

    #[test]
    fn holds_each_window_to_its_own_stop() {
        let chosen = ChosenStops {
            five_hour: None,
            weekly: Some(ChosenStop {
                stop_at: 90,
                until: None,
                hold: None,
            }),
        };
        for (five_hour, weekly, expected) in [
            (0.0, 79.9, Allowance::Normal),
            (0.0, 84.9, Allowance::FewAgents),
            (0.0, 85.0, Allowance::NoNewJobs),
            (0.0, 89.9, Allowance::NoNewJobs),
            (80.0, 50.0, Allowance::NoNewTasks),
            (0.0, 90.0, Allowance::NoNewTasks),
            (0.0, 95.0, Allowance::Pause),
        ] {
            let usage = UsageState {
                five_hour: level(five_hour),
                weekly: level(weekly),
                ..UsageState::default()
            };
            assert_eq!(decide_with(&usage, NOW, &chosen), expected, "{five_hour} and {weekly}");
        }
    }

    #[test]
    fn lets_the_fuller_window_decide() {
        for (five_hour, weekly, expected) in [
            (0.0, 69.9, Allowance::Normal),
            (70.0, 0.0, Allowance::FewAgents),
            (74.9, 10.0, Allowance::FewAgents),
            (75.0, 10.0, Allowance::NoNewJobs),
            (10.0, 79.9, Allowance::NoNewJobs),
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
