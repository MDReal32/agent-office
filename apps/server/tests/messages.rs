mod support;

use std::time::Duration;

use agent_office::claude::tool_use_decision::ToolUseDecision;
use agent_office::claude::tool_use_request::ToolUseRequest;
use agent_office::events::office_event::OfficeEvent;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use support::constants::{API, TEST_WORKSPACE};
use support::fake_github::FakeGithub;
use support::test_office::TestOffice;
use tokio::sync::broadcast;

const PIXEL_PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

struct ChatOffice {
    office: TestOffice,
    authorization: String,
    events: broadcast::Receiver<OfficeEvent>,
    _github: FakeGithub,
}

impl ChatOffice {
    async fn start() -> Self {
        let github = FakeGithub::start().await;
        let office = TestOffice::start(github.endpoints());
        let session = office.sign_in("member-code").await;
        let authorization = format!("Bearer {}", session["accessToken"].as_str().unwrap());
        let events = office.events().subscribe().receiver;

        Self {
            office,
            authorization,
            events,
            _github: github,
        }
    }

    async fn send(&self, message: Value) -> (StatusCode, Value) {
        let response = self
            .office
            .request(
                Method::POST,
                &format!("{API}/messages"),
                &self.authorization,
                Some(&message),
            )
            .await;

        (response.status, response.body)
    }

    /// The next event `matches` takes, skipping the others, within two seconds.
    async fn next_event(&mut self, matches: impl Fn(&OfficeEvent) -> bool) -> OfficeEvent {
        tokio::time::timeout(Duration::from_secs(2), async {
            loop {
                let event = self.events.recv().await.unwrap();
                if matches(&event) {
                    return event;
                }
            }
        })
        .await
        .expect("the event never came")
    }

    async fn chat_message_from(&mut self, actor_id: &str) -> Value {
        let event = self
            .next_event(|event| matches!(event, OfficeEvent::ChatMessage(message) if message.actor_id == actor_id))
            .await;

        serde_json::to_value(event).unwrap()
    }
}

#[tokio::test]
async fn starts_pm_from_the_workspace_root_with_the_project_settings_and_the_agents_environment() {
    let office = ChatOffice::start().await;
    tokio::task::yield_now().await;

    let started = office.office.claude.started();

    assert_eq!(started.len(), 1);
    let pm = &started[0];
    assert_eq!(pm.cwd, std::path::PathBuf::from(TEST_WORKSPACE));
    assert_eq!(pm.setting_sources, ["project"]);
    assert_eq!(pm.permission_mode, "default");
    assert_eq!(pm.agent, None);
    assert_eq!(pm.allowed_tools, ["Grep", "Glob"]);
    assert_eq!(pm.resume, None);
    assert!(
        pm.append_system_prompt
            .starts_with("You are the coordinator, working in the agent office")
    );
    assert!(pm.include_partial_messages && pm.agent_progress_summaries);
    assert_eq!(
        pm.environment.get("AGENT_OFFICE_SESSION").map(String::as_str),
        Some("1")
    );
    assert!(!pm.environment.contains_key("AGENT_OFFICE_GITHUB_CLIENT_SECRET"));
}

#[tokio::test]
async fn posts_the_founder_message_to_the_chat_hands_it_to_pm_and_relays_pm_reply() {
    let mut office = ChatOffice::start().await;

    let (status, body) = office.send(json!({ "text": "  How are we doing?  " })).await;

    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(body, json!({ "conversationId": null }));
    assert_eq!(
        office.chat_message_from("founder-octocat").await,
        json!({
            "type": "chat.message",
            "actorId": "founder-octocat",
            "text": "How are we doing?",
            "conversationId": null
        })
    );
    assert_eq!(
        office.chat_message_from("pm-coordinator").await["text"],
        "Heard: How are we doing?"
    );
    let finished = office
        .next_event(|event| matches!(event, OfficeEvent::TurnFinished { .. }))
        .await;
    assert_eq!(
        serde_json::to_value(finished).unwrap(),
        json!({ "type": "turn.finished", "actorId": "pm-coordinator", "costUsd": 0.25, "isError": false })
    );
    assert_eq!(
        office.office.claude.prompts()[0]["message"]["content"],
        "How are we doing?"
    );
}

#[tokio::test]
async fn keeps_the_founder_images_names_them_in_the_chat_and_hands_them_to_pm_before_the_text() {
    let mut office = ChatOffice::start().await;

    let (status, _) = office
        .send(json!({
            "text": "What is this?",
            "images": [{ "mediaType": "image/png", "data": PIXEL_PNG }]
        }))
        .await;

    assert_eq!(status, StatusCode::ACCEPTED);
    let said = office.chat_message_from("founder-octocat").await;
    let image_id = said["imageIds"][0].as_str().unwrap();
    let image = office
        .office
        .get(&format!("{API}/images/{image_id}"), Some(&office.authorization))
        .await;
    assert_eq!(image.status, StatusCode::OK);
    office.chat_message_from("pm-coordinator").await;
    let content = office.office.claude.prompts()[0]["message"]["content"].clone();
    assert_eq!(
        content,
        json!([
            { "type": "image", "source": { "type": "base64", "media_type": "image/png", "data": PIXEL_PNG } },
            { "type": "text", "text": "What is this?" }
        ])
    );
}

#[tokio::test]
async fn starts_an_agent_the_founder_addresses_in_a_session_of_its_own_kept_for_its_next_messages() {
    let mut office = ChatOffice::start().await;

    let (status, body) = office
        .send(json!({ "text": "@ba-assistant what is in the backlog?" }))
        .await;

    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(body, json!({ "conversationId": "ba-assistant" }));
    let started = office
        .next_event(|event| matches!(event, OfficeEvent::WorkStarted { .. }))
        .await;
    assert_eq!(serde_json::to_value(&started).unwrap()["actorId"], "ba-assistant");
    let reply = office.chat_message_from("ba-assistant").await;
    assert_eq!(reply["conversationId"], "ba-assistant");
    let finished = office
        .next_event(|event| matches!(event, OfficeEvent::WorkFinished { .. }))
        .await;
    assert_eq!(
        serde_json::to_value(finished).unwrap(),
        json!({
            "type": "work.finished",
            "actorId": "ba-assistant",
            "taskId": "fake-session-2",
            "status": "completed",
            "summary": "Heard: @ba-assistant what is in the backlog?",
            "usage": null,
            "sessionId": "fake-session-2"
        })
    );

    let (status, _) = office
        .send(json!({ "text": "And the bugs?", "conversationId": "ba-assistant" }))
        .await;

    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(
        office.chat_message_from("ba-assistant").await["text"],
        "Heard: And the bugs?"
    );
    let started = office.office.claude.started();
    assert_eq!(started.len(), 2);
    assert_eq!(started[1].agent.as_deref(), Some("ba-assistant"));
    assert!(
        started[1]
            .append_system_prompt
            .starts_with("You are working in the agent office")
    );
    assert_eq!(
        started[1].settings,
        Some(json!({ "env": { "CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH": "1" } }))
    );
}

#[tokio::test]
async fn denies_a_tool_call_that_needs_approval_and_shows_who_asked() {
    let mut office = ChatOffice::start().await;
    tokio::task::yield_now().await;

    let decision = office
        .office
        .claude
        .ask_to_use_tool(
            0,
            ToolUseRequest {
                tool_name: "Bash".to_owned(),
                input: json!({ "command": "git push" }),
                agent_id: None,
            },
        )
        .await;

    assert!(matches!(decision, ToolUseDecision::Deny { .. }));
    let denied = office
        .next_event(|event| matches!(event, OfficeEvent::PermissionDenied { .. }))
        .await;
    assert_eq!(
        serde_json::to_value(denied).unwrap(),
        json!({ "type": "permission.denied", "actorId": "pm-coordinator", "tool": "Bash" })
    );
}

#[tokio::test]
async fn refuses_a_conversation_the_office_cannot_write_to_and_an_empty_message() {
    let office = ChatOffice::start().await;
    let refused = [
        json!({ "text": "Hi", "conversationId": "session-1234" }),
        json!({ "text": "Hi", "conversationId": "pm-coordinator" }),
        json!({ "text": "   " }),
        json!({ "text": "Hi", "images": [{ "mediaType": "image/png", "data": "not base64!" }] }),
        json!({ "text": "x".repeat(20_001) }),
    ];

    for message in refused {
        let (status, _) = office.send(message.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{message}");
    }
    assert!(office.office.claude.prompts().is_empty());
}
