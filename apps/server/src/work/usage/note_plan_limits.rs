use jiff::Timestamp;

use super::usage_state::UsageState;
use super::window_level::WindowLevel;
use crate::limits::plan_limit_window::PlanLimitWindow;
use crate::limits::plan_limits::PlanLimits;

/// Takes over a reading of the plan's limits. A window Claude Code gives no number for is unknown.
pub fn note_plan_limits(usage: &mut UsageState, limits: &PlanLimits, now: i64) {
    if !limits.available {
        usage.five_hour = None;
        usage.weekly = None;
        usage.no_windows_read_at = Some(now);
        return;
    }
    let to_level = |window: &PlanLimitWindow| WindowLevel {
        used: window.utilization,
        resets_at: window
            .resets_at
            .as_ref()
            .and_then(|resets_at| resets_at.parse::<Timestamp>().ok())
            .map(Timestamp::as_second),
        read_at: now,
    };
    usage.five_hour = limits.five_hour.as_ref().map(to_level).or(usage.five_hour);
    usage.weekly = limits.weekly.as_ref().map(to_level).or(usage.weekly);
    usage.no_windows_read_at = None;
}

#[cfg(test)]
mod tests {
    use super::note_plan_limits;
    use crate::limits::plan_limit_window::PlanLimitWindow;
    use crate::limits::plan_limits::PlanLimits;
    use crate::work::usage::usage_state::UsageState;

    #[test]
    fn reads_a_window_with_its_reset_and_leaves_an_unread_one_unknown() {
        let mut usage = UsageState::default();
        let limits = PlanLimits {
            available: true,
            five_hour: None,
            weekly: Some(PlanLimitWindow {
                utilization: 80.0,
                resets_at: Some("2026-12-27T06:00:00.123+00:00".to_owned()),
            }),
        };

        note_plan_limits(&mut usage, &limits, 5);

        let weekly = usage.weekly.unwrap();
        assert_eq!(
            (weekly.used, weekly.resets_at, weekly.read_at),
            (80.0, Some(1_798_351_200), 5)
        );
        assert_eq!((usage.five_hour, usage.no_windows_read_at), (None, None));
    }

    #[test]
    fn notes_a_plan_without_windows() {
        let mut usage = UsageState::default();

        note_plan_limits(&mut usage, &PlanLimits::default(), 5);

        assert_eq!(usage.no_windows_read_at, Some(5));
    }
}
