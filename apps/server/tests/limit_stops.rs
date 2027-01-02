mod support;

use std::sync::Arc;

use agent_office::work::tasks::task_state::TaskState;
use agent_office::work::usage::full_hours::FullHours;
use agent_office::work::usage::limit_window::LimitWindow;
use agent_office::work::usage::stop_choice::StopChoice;
use agent_office::work::usage::stop_hold::StopHold;
use axum::http::{Method, StatusCode};
use futures_util::FutureExt;
use serde_json::{Value, json};

use support::constants::API;
use support::play_good_agent::play_good_agent;
use support::roster_office::RosterOffice;
use support::work_office::WorkOffice;

const HOUR: i64 = 60 * 60;
const WEEK: i64 = 7 * 24 * 60 * 60;

fn stop(answer: &Value, window: &str) -> (Value, Value, Value) {
    let stop = &answer[window];

    (
        stop["stopAt"].clone(),
        stop["pauseAt"].clone(),
        stop["isChosen"].clone(),
    )
}

#[tokio::test]
async fn sets_each_window_apart_and_takes_it_back_to_the_usual() {
    let office = RosterOffice::start().await;

    let (status, usual) = office.send(Method::GET, "/limits/stops", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(stop(&usual, "fiveHour"), (json!(80), json!(85), json!(false)));

    let choice = json!({ "stopAt": 90, "hold": "week" });
    let (status, chosen) = office.send(Method::PUT, "/limits/stops/weekly", Some(&choice)).await;
    assert_eq!(status, StatusCode::OK, "{chosen}");
    assert_eq!(stop(&chosen, "weekly"), (json!(90), json!(95), json!(true)));
    assert!(chosen["weekly"]["until"].is_string());
    assert_eq!(chosen["weekly"]["hold"], json!("week"));
    assert_eq!(chosen["weekly"]["noNewJobsAt"], json!(85));
    assert_eq!(chosen["fiveHour"]["hold"], Value::Null);
    assert_eq!(stop(&chosen, "fiveHour"), (json!(80), json!(85), json!(false)));

    let choice = json!({ "stopAt": 75, "hold": "always" });
    let (_, both) = office.send(Method::PUT, "/limits/stops/five-hour", Some(&choice)).await;
    assert_eq!(stop(&both, "fiveHour"), (json!(75), json!(80), json!(true)));
    assert_eq!(both["fiveHour"]["until"], Value::Null);
    assert_eq!(both["fiveHour"]["hold"], json!("always"));
    assert_eq!(stop(&both, "weekly"), (json!(90), json!(95), json!(true)));

    let choice = json!({ "stopAt": 100, "hold": "next-day" });
    let (_, for_today) = office.send(Method::PUT, "/limits/stops/five-hour", Some(&choice)).await;
    assert_eq!(for_today["fiveHour"]["hold"], json!("next-day"));
    assert!(for_today["fiveHour"]["until"].as_str().unwrap().ends_with(":00:00Z"));
    let choice = json!({ "stopAt": 75, "hold": "always" });
    office.send(Method::PUT, "/limits/stops/five-hour", Some(&choice)).await;

    let (_, back) = office.send(Method::DELETE, "/limits/stops/weekly", None).await;
    assert_eq!(stop(&back, "weekly"), (json!(80), json!(85), json!(false)));
    assert_eq!(stop(&back, "fiveHour"), (json!(75), json!(80), json!(true)));
}

#[tokio::test]
async fn only_the_superadmin_sets_a_stop_and_only_a_sensible_one() {
    let office = RosterOffice::start().await;
    let path = format!("{API}/limits/stops/weekly");
    let choice = json!({ "stopAt": 90, "hold": "week" });

    for method in [Method::PUT, Method::DELETE] {
        let refused = office
            .office
            .request(method, &path, &office.member, Some(&choice))
            .await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN);
    }
    let seen = office
        .office
        .request(Method::GET, &format!("{API}/limits/stops"), &office.member, None)
        .await;
    assert_eq!(seen.body["weekly"]["stopAt"], 80);
    let unknown = office.office.get(&format!("{API}/limits/stops"), None).await;
    assert_eq!(unknown.status, StatusCode::UNAUTHORIZED);

    for wrong in [
        json!({ "stopAt": 101, "hold": "week" }),
        json!({ "stopAt": 74, "hold": "week" }),
        json!({ "stopAt": 90, "hold": "year" }),
        json!({ "stopAt": 90 }),
    ] {
        let (status, _) = office.send(Method::PUT, "/limits/stops/weekly", Some(&wrong)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{wrong}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn goes_on_past_the_usual_stop_until_the_chosen_one_ends() {
    let mut office = WorkOffice::start(Arc::new(|turn| play_good_agent(turn).boxed()));
    office.claude.set_usage(0.0, 82.0);
    let choice = StopChoice {
        stop_at: 90,
        hold: StopHold::Week,
    };

    let first = office.ask_for("add a wish list");
    office.tick().await;
    assert_eq!(office.tasks()[0].state, TaskState::Waiting);

    let usage = &office.state.work.tools.usage;
    usage.choose_stop(LimitWindow::Weekly, Some(choice)).unwrap();
    office.work_until(|office| office.has_passed(first)).await;

    office.restart().await;
    let stop_after = |office: &WorkOffice| {
        office
            .state
            .work
            .tools
            .usage
            .window_thresholds()
            .weekly
            .no_new_tasks_from
    };
    assert_eq!(stop_after(&office), 90);
    office.pass_time(WEEK);
    assert_eq!(stop_after(&office), 80);
}

#[tokio::test(flavor = "multi_thread")]
async fn holds_each_stop_until_its_own_window_starts_anew() {
    let mut office = WorkOffice::start(Arc::new(|turn| play_good_agent(turn).boxed()));
    let five_hour = |resets_at: Value| json!({ "utilization": 10.0, "resets_at": resets_at });
    let weekly = json!({ "utilization": 20.0, "resets_at": "2026-12-30T12:00:00Z" });
    office.claude.set_windows(five_hour(Value::Null), weekly.clone());
    office.state.work.tools.usage.refresh().await;
    let choice = StopChoice {
        stop_at: 100,
        hold: StopHold::NextReset,
    };
    for window in [LimitWindow::FiveHour, LimitWindow::Weekly] {
        office.state.work.tools.usage.choose_stop(window, Some(choice)).unwrap();
    }
    let ends = |office: &WorkOffice| {
        let chosen = office.state.work.tools.usage.chosen_stops();
        [chosen.five_hour, chosen.weekly].map(|stop| stop.map(|stop| stop.until))
    };
    let at = |time: &str| Some(time.parse::<jiff::Timestamp>().unwrap().as_second());
    let (first_reset, weekly_reset) = (at("2026-12-28T12:00:00Z"), at("2026-12-30T12:00:00Z"));
    assert_eq!(ends(&office), [Some(None), Some(weekly_reset)]);

    office
        .claude
        .set_windows(five_hour(json!("2026-12-28T12:00:00Z")), weekly.clone());
    office.pass_time(HOUR);
    office.state.work.tools.usage.refresh().await;
    assert_eq!(ends(&office), [Some(first_reset), Some(weekly_reset)]);

    office.restart().await;
    office
        .claude
        .set_windows(five_hour(json!("2026-12-28T17:00:00Z")), weekly);
    office.pass_time(HOUR);
    office.state.work.tools.usage.refresh().await;
    assert_eq!(ends(&office), [Some(first_reset), Some(weekly_reset)]);

    office.pass_time(first_reset.unwrap() - office.state.work.tools.clock.now());
    assert_eq!(ends(&office), [None, Some(weekly_reset)]);
    office.pass_time(weekly_reset.unwrap() - office.state.work.tools.clock.now());
    assert_eq!(ends(&office), [None, None]);
}

#[tokio::test]
async fn reads_the_plan_when_a_stop_that_ends_with_its_window_is_saved() {
    let office = RosterOffice::start().await;
    office.office.claude.set_usage(json!({
        "rate_limits_available": true,
        "rate_limits": {
            "five_hour": { "utilization": 42, "resets_at": null },
            "seven_day": { "utilization": 42, "resets_at": "2099-01-04T06:00:00Z" },
        },
    }));
    let choice = json!({ "stopAt": 100, "hold": "next-reset" });

    office.send(Method::PUT, "/limits/stops/five-hour", Some(&choice)).await;
    let (status, both) = office.send(Method::PUT, "/limits/stops/weekly", Some(&choice)).await;

    assert_eq!(status, StatusCode::OK, "{both}");
    assert_eq!(both["weekly"]["until"], "2099-01-04T06:00:00Z");
    assert_eq!(both["fiveHour"]["until"], Value::Null);
    for window in ["weekly", "fiveHour"] {
        assert_eq!(both[window]["hold"], "next-reset");
        assert_eq!(stop(&both, window), (json!(100), json!(100), json!(true)));
    }
}

#[tokio::test]
async fn only_the_superadmin_sets_the_hours_of_full_use_and_the_stops_stay_as_they_are() {
    let office = RosterOffice::start().await;
    let hours = json!({ "enabled": true, "from": "23:00", "to": "07:30" });

    let (_, before) = office.send(Method::GET, "/limits/stops", None).await;
    assert_eq!(before["fullHours"]["enabled"], false);
    let (status, after) = office.send(Method::PUT, "/limits/full-hours", Some(&hours)).await;

    assert_eq!(status, StatusCode::OK, "{after}");
    for (field, value) in hours.as_object().unwrap() {
        assert_eq!(&after["fullHours"][field], value);
    }
    assert_eq!(stop(&after, "fiveHour"), stop(&before, "fiveHour"));
    let refused = office
        .office
        .request(
            Method::PUT,
            &format!("{API}/limits/full-hours"),
            &office.member,
            Some(&hours),
        )
        .await;
    assert_eq!(refused.status, StatusCode::FORBIDDEN);
    for wrong in [
        json!({ "enabled": true, "from": "25:00", "to": "07:00" }),
        json!({ "enabled": true, "from": "07:00", "to": "07:00" }),
        json!({ "from": "01:00", "to": "07:00" }),
    ] {
        let (status, _) = office.send(Method::PUT, "/limits/full-hours", Some(&wrong)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{wrong}");
    }
}

/// The test's clock starts at noon.
#[tokio::test(flavor = "multi_thread")]
async fn uses_the_whole_five_hour_limit_in_the_hours_set_for_it_and_only_when_switched_on() {
    let mut office = WorkOffice::start(Arc::new(|turn| play_good_agent(turn).boxed()));
    office.claude.set_usage(94.0, 20.0);
    let hours = |enabled| FullHours {
        enabled,
        from: "13:00".to_owned(),
        to: "15:00".to_owned(),
    };
    let set = |office: &WorkOffice, enabled| {
        office.state.work.tools.usage.set_full_hours(hours(enabled)).unwrap();
    };
    let stop_after = |office: &WorkOffice| {
        let thresholds = office.state.work.tools.usage.window_thresholds();
        (
            thresholds.five_hour.no_new_tasks_from,
            thresholds.weekly.no_new_tasks_from,
        )
    };
    let first = office.ask_for("add a wish list");
    set(&office, true);
    office.tick().await;
    assert_eq!(office.tasks()[0].state, TaskState::Waiting);

    office.pass_time(HOUR);
    assert_eq!(stop_after(&office), (100, 80));
    set(&office, false);
    assert_eq!(stop_after(&office), (80, 80));
    set(&office, true);
    office.restart().await;
    assert_eq!(stop_after(&office), (100, 80));
    office.work_until(|office| office.has_passed(first)).await;

    office.pass_time(2 * HOUR);
    assert_eq!(stop_after(&office), (80, 80));
}
