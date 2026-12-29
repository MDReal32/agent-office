use serde_json::Value;

use super::constants::{CREDITS_REQUIRED, UNKNOWN_LIMIT_PAUSE, WARNED};
use super::usage_state::UsageState;
use super::window_level::WindowLevel;
use crate::limits::constants::REJECTED;

/// Takes over what a `rate_limit_event` says. A window it doesn't name stays as it was read before.
/// The event of a plan without windows only counts once Claude warns or refuses. A model that needs
/// credits refuses for itself alone: the plan still pays for the others, such as its backup model.
pub fn note_rate_limit_event(usage: &mut UsageState, info: &Value, now: i64) {
    if info["errorCode"] == CREDITS_REQUIRED {
        return;
    }
    let read = |name: &str| read_window(&info["unifiedWindows"][name], now);
    let (five_hour, weekly) = (read("five_hour"), read("seven_day"));
    if five_hour.is_none() && weekly.is_none() {
        let status = info["status"].as_str().unwrap_or_default();
        let knows_a_window = usage.five_hour.is_some() || usage.weekly.is_some();
        if status == REJECTED || (status == WARNED && !knows_a_window) {
            let resets_at = info["resetsAt"].as_i64().filter(|&resets_at| resets_at > now);
            usage.limited_until = Some(resets_at.unwrap_or(now + UNKNOWN_LIMIT_PAUSE));
        }
        return;
    }
    usage.five_hour = five_hour.or(usage.five_hour);
    usage.weekly = weekly.or(usage.weekly);
    usage.no_windows_read_at = None;
}

/// Claude Code gives a window's use from 0 to 1.
fn read_window(window: &Value, now: i64) -> Option<WindowLevel> {
    let used = if window["status"] == REJECTED {
        100.0
    } else {
        window["utilization"].as_f64()? * 100.0
    };

    Some(WindowLevel {
        used,
        resets_at: window["resetsAt"].as_i64(),
        read_at: now,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::note_rate_limit_event;
    use crate::work::usage::constants::UNKNOWN_LIMIT_PAUSE;
    use crate::work::usage::usage_state::UsageState;
    use crate::work::usage::window_level::WindowLevel;

    const NOW: i64 = 1_798_200_000;

    #[test]
    fn reads_the_event_claude_code_really_sends() {
        let event: Value = serde_json::from_str(include_str!("../../testing/rate_limit_event.json")).unwrap();
        let mut usage = UsageState::default();

        note_rate_limit_event(&mut usage, &event["rate_limit_info"], NOW);

        assert_eq!(
            usage,
            UsageState {
                five_hour: Some(WindowLevel {
                    used: 6.0,
                    resets_at: Some(1_798_221_600),
                    read_at: NOW
                }),
                weekly: Some(WindowLevel {
                    used: 67.0,
                    resets_at: Some(1_798_351_200),
                    read_at: NOW
                }),
                ..UsageState::default()
            }
        );
    }

    #[test]
    fn lets_the_office_go_on_when_one_model_alone_is_out_of_credits() {
        let event: Value = serde_json::from_str(include_str!("../../testing/credits_required_event.json")).unwrap();
        let mut usage = UsageState::default();

        note_rate_limit_event(&mut usage, &event["rate_limit_info"], NOW);

        assert_eq!(usage, UsageState::default());
    }

    #[test]
    fn keeps_what_it_knew_of_a_window_the_event_leaves_out() {
        let known = WindowLevel {
            used: 50.0,
            resets_at: None,
            read_at: NOW - 10,
        };
        let mut usage = UsageState {
            weekly: Some(known),
            ..UsageState::default()
        };

        note_rate_limit_event(
            &mut usage,
            &json!({ "unifiedWindows": { "five_hour": { "status": "rejected" } } }),
            NOW,
        );

        assert_eq!(usage.weekly, Some(known));
        assert_eq!(usage.five_hour.unwrap().used, 100.0);
    }

    #[test]
    fn pauses_on_claudes_own_warning_when_there_are_no_windows() {
        for (status, limited_until) in [
            ("allowed", None),
            ("allowed_warning", Some(NOW + UNKNOWN_LIMIT_PAUSE)),
            ("rejected", Some(NOW + UNKNOWN_LIMIT_PAUSE)),
        ] {
            let mut usage = UsageState::default();
            note_rate_limit_event(&mut usage, &json!({ "status": status }), NOW);
            assert_eq!(usage.limited_until, limited_until, "{status}");
        }
        let mut usage = UsageState::default();
        note_rate_limit_event(&mut usage, &Value::Null, NOW);
        assert_eq!(usage, UsageState::default());
    }
}
