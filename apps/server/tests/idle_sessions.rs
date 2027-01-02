mod support;

use std::time::Duration;

use agent_office::events::office_event::OfficeEvent;
use serde_json::{Value, json};
use support::chat_office::ChatOffice;
use support::fake_claude::HANG;

async fn let_pass(seconds: u64) {
    tokio::time::pause();
    settle().await;
    tokio::time::advance(Duration::from_secs(seconds)).await;
    settle().await;
    tokio::time::resume();
}

async fn settle() {
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
}

async fn write(office: &mut ChatOffice, text: &str) -> Value {
    office.send(json!({ "text": text })).await;
    office.chat_message_from("pm-coordinator").await
}

#[tokio::test]
async fn ends_an_idle_session_and_resumes_it_with_the_next_message() {
    let mut office = ChatOffice::start().await;
    write(&mut office, "Morning").await;

    let_pass(110).await;
    assert!(office.office.claude.is_open(0));
    let_pass(20).await;

    assert!(!office.office.claude.is_open(0));
    assert_eq!(write(&mut office, "Still there?").await["text"], "Heard: Still there?");
    let started = office.office.claude.started();
    assert_eq!(started.len(), 2);
    assert_eq!(started[1].resume.as_deref(), Some("fake-session-1"));
}

#[tokio::test]
async fn ends_an_idle_agents_session_and_resumes_it_with_the_next_message() {
    let mut office = ChatOffice::start().await;
    office.send(json!({ "text": "@ba-assistant morning" })).await;
    office.chat_message_from("ba-assistant").await;

    let_pass(130).await;
    assert!(!office.office.claude.is_open(0));
    office
        .send(json!({ "text": "Still there?", "conversationId": "ba-assistant" }))
        .await;

    assert_eq!(
        office.chat_message_from("ba-assistant").await["text"],
        "Heard: Still there?"
    );
    assert_eq!(
        office.office.claude.started()[1].resume.as_deref(),
        Some("fake-session-1")
    );
}

#[tokio::test]
async fn never_ends_a_session_in_the_middle_of_a_turn() {
    let office = ChatOffice::start().await;
    office.send(json!({ "text": HANG })).await;

    let_pass(3600).await;

    assert!(office.office.claude.is_open(0));
}

#[tokio::test]
async fn says_that_pm_stopped_in_a_turn_and_starts_it_again_with_the_next_message() {
    let mut office = ChatOffice::start().await;
    office.send(json!({ "text": HANG })).await;
    settle().await;

    office.office.claude.crash(0);

    let ended = office
        .next_event(|event| matches!(event, OfficeEvent::SessionEnded { .. }))
        .await;
    assert_eq!(
        serde_json::to_value(ended).unwrap(),
        json!({ "type": "session.ended", "actorId": "pm-coordinator" })
    );
    assert_eq!(write(&mut office, "Again?").await["text"], "Heard: Again?");
}

#[tokio::test]
async fn fails_an_agents_work_when_its_session_stops_and_starts_it_again_with_the_next_message() {
    let mut office = ChatOffice::start().await;
    office
        .send(json!({ "text": HANG, "conversationId": "ba-assistant" }))
        .await;
    settle().await;

    office.office.claude.crash(0);

    let finished = office
        .next_event(|event| matches!(event, OfficeEvent::WorkFinished { .. }))
        .await;
    assert_eq!(serde_json::to_value(finished).unwrap()["status"], "failed");
    office
        .send(json!({ "text": "Again?", "conversationId": "ba-assistant" }))
        .await;
    assert_eq!(office.chat_message_from("ba-assistant").await["text"], "Heard: Again?");
}
