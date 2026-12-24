use super::plan_limit_window::PlanLimitWindow;
use super::plan_limits::PlanLimits;
use super::usage_response::UsageResponse;
use super::usage_window::UsageWindow;

pub fn to_plan_limits(usage: UsageResponse) -> PlanLimits {
    let Some(limits) = usage.rate_limits.filter(|_| usage.rate_limits_available) else {
        return PlanLimits::default();
    };
    let to_window = |window: Option<UsageWindow>| {
        let window = window?;

        Some(PlanLimitWindow {
            utilization: window.utilization?,
            resets_at: window.resets_at,
        })
    };

    PlanLimits {
        available: true,
        five_hour: to_window(limits.five_hour),
        weekly: to_window(limits.seven_day),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::to_plan_limits;
    use crate::limits::plan_limit_window::PlanLimitWindow;
    use crate::limits::plan_limits::PlanLimits;

    #[test]
    fn reads_the_five_hour_and_weekly_windows() {
        let usage = serde_json::from_value(json!({
            "rate_limits_available": true,
            "rate_limits": {
                "five_hour": { "utilization": 42, "resets_at": "2026-12-24T18:00:00Z" },
                "seven_day": { "utilization": null, "resets_at": null },
                "seven_day_opus": null
            }
        }))
        .unwrap();

        assert_eq!(
            to_plan_limits(usage),
            PlanLimits {
                available: true,
                five_hour: Some(PlanLimitWindow {
                    utilization: 42.0,
                    resets_at: Some("2026-12-24T18:00:00Z".to_owned())
                }),
                weekly: None,
            }
        );
    }

    #[test]
    fn is_unavailable_without_plan_limits_such_as_for_an_api_key() {
        for usage in [
            json!({ "rate_limits_available": false, "rate_limits": null }),
            json!({ "rate_limits_available": true, "rate_limits": null }),
        ] {
            assert_eq!(
                to_plan_limits(serde_json::from_value(usage).unwrap()),
                PlanLimits::default()
            );
        }
    }
}
