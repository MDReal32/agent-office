mod support;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use support::agents::{researcher, with};
use support::constants::API;
use support::roster_office::RosterOffice;

const DRAFTS: &str = "/roster/agent-drafts";

async fn start() -> RosterOffice {
    let office = RosterOffice::start().await;
    office
        .office
        .claude
        .set_answer(json!({ "reply": "Drafted Leyla.", "roomId": "lab", "agent": researcher() }));

    office
}

fn ask(text: &str) -> Value {
    json!({ "messages": [{ "author": "founder", "text": text }], "current": null, "editing": null })
}

fn last_prompt(office: &RosterOffice) -> String {
    let prompt = office.office.claude.prompts().pop().unwrap();

    prompt["message"]["content"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn answers_with_claudes_agent_its_room_and_reply_and_saves_nothing() {
    let office = start().await;

    let (status, answer) = office
        .send(Method::POST, DRAFTS, Some(&ask("I want a researcher.")))
        .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        answer,
        json!({ "reply": "Drafted Leyla.", "roomId": "lab", "agent": researcher() })
    );
    assert!(!office.has_file(".claude/agents/researcher.md"));
    let prompt = last_prompt(&office);
    assert!(prompt.contains("- management: pm, ba\n- lab: no departments yet"));
    assert!(prompt.contains("Founder: I want a researcher."));
    assert!(prompt.contains("- ba-assistant (Nigar, ba)"));
    let options = office.office.claude.started().pop().unwrap();
    assert_eq!(options.tools, Some(vec![]));
    assert!(options.setting_sources.is_empty());
    assert!(options.is_one_off);
}

#[tokio::test]
async fn keeps_a_department_in_the_room_that_holds_it_and_a_saved_agents_id() {
    let office = start().await;
    let renamed = with(researcher(), json!({ "id": "renamed", "department": "ba" }));
    office
        .office
        .claude
        .set_answer(json!({ "reply": "Done.", "roomId": "lab", "agent": renamed }));
    let half_filled = with(researcher(), json!({ "id": "ba-assistant", "description": "" }));

    let (status, answer) = office
        .send(
            Method::POST,
            DRAFTS,
            Some(&json!({
                "messages": [{ "author": "founder", "text": "Make it read only." }],
                "current": { "roomId": "management", "agent": half_filled },
                "editing": "ba-assistant"
            })),
        )
        .await;

    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["roomId"], "management");
    assert_eq!(answer["agent"]["id"], "ba-assistant");
    let prompt = last_prompt(&office);
    assert!(prompt.contains("changing the saved agent ba-assistant"));
    assert!(!prompt.contains("- ba-assistant (Nigar, ba)"));
}

#[tokio::test]
async fn refuses_a_wrong_answer_an_unknown_agent_and_a_wrong_request() {
    let office = start().await;
    let send = |body: Value| {
        let office = &office;
        async move { office.send(Method::POST, DRAFTS, Some(&body)).await }
    };

    let (status, _) = send(with(ask("Change it."), json!({ "editing": "ghost" }))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = send(ask(" ")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = send(ask(&"a".repeat(4001))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = send(with(
        ask(""),
        json!({ "messages": [{ "author": "claude", "text": "Hello." }] }),
    ))
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _) = send(with(ask(""), json!({ "messages": [] }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(office.office.claude.started().is_empty());

    let wrong = with(researcher(), json!({ "tools": "Read" }));
    office
        .office
        .claude
        .set_answer(json!({ "reply": "Done.", "roomId": "lab", "agent": wrong }));
    let (status, answer) = send(ask("I want a researcher.")).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(
        answer["message"].as_str().unwrap().contains("agent.tools"),
        "it says which field is wrong: {answer}"
    );
}

#[tokio::test]
async fn drafts_a_new_agent_for_everyone_and_a_saved_ones_change_for_the_superadmin_only() {
    let office = start().await;
    office
        .office
        .claude
        .set_answer(json!({ "reply": "Done.", "roomId": "lab", "agent": researcher() }));
    let as_member = |body: Value| {
        let office = &office;
        async move {
            office
                .office
                .request(Method::POST, &format!("{API}{DRAFTS}"), &office.member, Some(&body))
                .await
                .status
        }
    };

    let change = with(ask("Change it."), json!({ "editing": "ba-assistant" }));
    assert_eq!(as_member(change).await, StatusCode::FORBIDDEN);
    assert!(office.office.claude.started().is_empty());
    assert_eq!(as_member(ask("I want a researcher.")).await, StatusCode::OK);
}
