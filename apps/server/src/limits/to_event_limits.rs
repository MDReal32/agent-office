use jiff::Timestamp;
use serde_json::Value;

use super::constants::REJECTED;
use super::plan_limit_window::PlanLimitWindow;
use super::plan_limits::PlanLimits;

/// The limits as a `rate_limit_event` says them, or None when it leaves out a window.
pub fn to_event_limits(info: &Value) -> Option<PlanLimits> {
    let read = |name: &str| read_window(&info["unifiedWindows"][name]);

    Some(PlanLimits {
        available: true,
        five_hour: Some(read("five_hour")?),
        weekly: Some(read("seven_day")?),
    })
}

/// Claude Code gives a window's use from 0 to 1, and its reset in seconds.
fn read_window(window: &Value) -> Option<PlanLimitWindow> {
    let utilization = if window["status"] == REJECTED {
        100.0
    } else {
        (window["utilization"].as_f64()? * 100.0).round()
    };
    let resets_at = window["resetsAt"]
        .as_i64()
        .and_then(|seconds| Timestamp::from_second(seconds).ok())
        .map(|resets_at| resets_at.to_string());

    Some(PlanLimitWindow { utilization, resets_at })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::to_event_limits;

    #[test]
    fn reads_the_event_claude_code_really_sends() {
        let event: Value = serde_json::from_str(include_str!("../testing/rate_limit_event.json")).unwrap();

        let limits = to_event_limits(&event["rate_limit_info"]).unwrap();

        assert_eq!(
            serde_json::to_value(limits).unwrap(),
            json!({
                "available": true,
                "fiveHour": { "utilization": 6.0, "resetsAt": "2026-12-25T18:00:00Z" },
                "weekly": { "utilization": 67.0, "resetsAt": "2026-12-27T06:00:00Z" }
            })
        );
    }

    #[test]
    fn says_nothing_of_a_window_that_is_left_out() {
        let five_hour_alone = json!({ "unifiedWindows": { "five_hour": { "status": "rejected" } } });

        assert_eq!(to_event_limits(&five_hour_alone), None);
        assert_eq!(to_event_limits(&json!({ "status": "allowed" })), None);
    }
}
