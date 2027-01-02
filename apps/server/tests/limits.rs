mod support;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use agent_office::limits::limits_service::LimitsService;
use agent_office::limits::plan_limits::PlanLimits;
use agent_office::session::constants::CLAUDE_TOKEN_VARIABLE;
use agent_office::session::running_sessions::RunningSessions;
use agent_office::settings::environment::Environment;
use axum::http::StatusCode;
use serde_json::{Value, json};
use support::chat_office::ChatOffice;
use support::constants::API;
use support::fake_claude::FakeClaude;

fn usage(five_hour: u32) -> Value {
    json!({
        "rate_limits_available": true,
        "rate_limits": {
            "five_hour": { "utilization": five_hour, "resets_at": "2026-12-24T18:00:00Z" },
            "seven_day": { "utilization": 7, "resets_at": null }
        }
    })
}

async fn read_limits(office: &ChatOffice) -> Value {
    let response = office
        .office
        .get(&format!("{API}/limits"), Some(&office.authorization))
        .await;
    assert_eq!(response.status, StatusCode::OK);

    response.body
}

#[tokio::test]
async fn starts_claude_code_for_the_limits_only_now_and_then_while_no_session_runs() {
    let office = ChatOffice::start().await;
    tokio::time::pause();
    let claude = &office.office.claude;
    claude.set_usage(usage(42));

    let limits = read_limits(&office).await;
    assert_eq!(
        limits,
        json!({
            "available": true,
            "fiveHour": { "utilization": 42.0, "resetsAt": "2026-12-24T18:00:00Z" },
            "weekly": { "utilization": 7.0, "resetsAt": null }
        })
    );
    assert!(claude.started()[0].is_one_off);
    assert!(!claude.is_open(0));
    for _ in 0..9 {
        tokio::time::sleep(Duration::from_mins(1)).await;
        read_limits(&office).await;
    }
    assert_eq!(claude.started().len(), 1);

    tokio::time::sleep(Duration::from_mins(1)).await;
    read_limits(&office).await;
    assert_eq!(claude.started().len(), 2);
}

#[tokio::test]
async fn asks_the_session_that_runs_instead_of_starting_another() {
    let mut office = ChatOffice::start().await;
    tokio::time::pause();
    office.office.claude.set_usage(usage(42));
    office.send(json!({ "text": "Morning" })).await;
    office.chat_message_from("pm-coordinator").await;

    assert_eq!(read_limits(&office).await["fiveHour"]["utilization"], 42.0);
    read_limits(&office).await;

    assert_eq!(office.office.claude.started().len(), 1);
    assert_eq!(office.office.claude.usage_requests(), 1);
}

#[tokio::test]
async fn shows_limits_that_cannot_be_read_as_unavailable_and_needs_a_sign_in() {
    let office = ChatOffice::start().await;

    assert_eq!(
        read_limits(&office).await,
        json!({ "available": false, "fiveHour": null, "weekly": null })
    );
    let anonymous = office.office.get(&format!("{API}/limits"), None).await;
    assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
}

fn limits_of_a_token(claude: &FakeClaude) -> LimitsService {
    let environment = Environment::from([(CLAUDE_TOKEN_VARIABLE.to_owned(), "a token".to_owned())]);

    LimitsService {
        workspace_root: Arc::new(PathBuf::from(".")),
        agent_environment: Arc::new(environment),
        claude: claude.starter(),
        running: RunningSessions::default(),
        last_reading: tokio::sync::Mutex::default(),
        last_event: std::sync::Mutex::default(),
    }
}

fn five_hours(limits: &PlanLimits) -> Option<f64> {
    limits.five_hour.as_ref().map(|window| window.utilization)
}

#[tokio::test(start_paused = true)]
async fn reads_the_limits_of_a_token_from_what_comes_with_an_answer() {
    let claude = FakeClaude::default();
    claude.set_usage(json!({ "rate_limits_available": false }));
    let event: Value = serde_json::from_str(include_str!("../src/testing/rate_limit_event.json")).unwrap();
    claude.set_usage_event(event.clone());
    let limits = limits_of_a_token(&claude);

    assert_eq!(five_hours(&limits.read().await), Some(6.0));
    limits.read().await;
    assert_eq!((claude.started().len(), claude.usage_requests()), (1, 0));

    tokio::time::sleep(Duration::from_mins(1)).await;
    let mut newer = event["rate_limit_info"].clone();
    newer["unifiedWindows"]["five_hour"]["utilization"] = json!(0.86);
    limits.note_event(&newer);
    assert_eq!(five_hours(&limits.read().await), Some(86.0));
    assert_eq!(claude.started().len(), 1);
}

#[tokio::test]
async fn never_takes_a_token_without_a_reading_for_a_plan_without_limits() {
    let claude = FakeClaude::default();
    claude.set_usage(json!({ "rate_limits_available": false }));

    assert_eq!(limits_of_a_token(&claude).read_fresh().await, None);
}
