mod support;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use support::constants::{API, FOREIGN_HOST, OFFICE_HOST};
use support::fake_github::FakeGithub;
use support::office_response::OfficeResponse;
use support::test_office::TestOffice;

const SESSION_ID: &str = "464ad7ab-6e26-41d1-9db0-4e95d76d6a2e";

fn activity_request(body: &Value, host: &str, content_type: &str, origin: Option<&str>) -> Request<Body> {
    let mut request = Request::builder()
        .method(Method::POST)
        .uri(format!("{API}/activity"))
        .header(header::HOST, host)
        .header(header::CONTENT_TYPE, content_type);
    if let Some(origin) = origin {
        request = request.header(header::ORIGIN, origin);
    }

    request.body(Body::from(body.to_string())).unwrap()
}

async fn report(office: &TestOffice, body: Value) -> OfficeResponse {
    office
        .send(activity_request(&body, OFFICE_HOST, "application/json", None))
        .await
}

fn stop() -> Value {
    json!({ "hook_event_name": "Stop", "session_id": SESSION_ID })
}

async fn signed_in_office(github: &FakeGithub) -> (TestOffice, String) {
    let office = TestOffice::start(github.endpoints());
    let session = office.sign_in("member-code").await;

    (office, format!("Bearer {}", session["accessToken"].as_str().unwrap()))
}

#[tokio::test]
async fn takes_a_hook_report_without_a_sign_in_and_seats_the_session_and_its_subagent() {
    let github = FakeGithub::start().await;
    let (office, authorization) = signed_in_office(&github).await;

    let prompted = report(
        &office,
        json!({ "hook_event_name": "UserPromptSubmit", "session_id": SESSION_ID, "prompt": "Look around" }),
    )
    .await;
    let delegated = report(
        &office,
        json!({
            "hook_event_name": "PreToolUse", "session_id": SESSION_ID, "tool_name": "Agent", "tool_use_id": "toolu_1",
            "tool_input": { "subagent_type": "superpowers:code-reviewer", "prompt": "Review the diff" }
        }),
    )
    .await;

    assert_eq!(
        (prompted.status, delegated.status),
        (StatusCode::ACCEPTED, StatusCode::ACCEPTED)
    );
    let floor_plan = office
        .get(&format!("{API}/floor-plan"), Some(&authorization))
        .await
        .body;
    let occupant_ids: Vec<_> = floor_plan["occupants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|occupant| occupant["id"].as_str().unwrap().to_owned())
        .collect();
    assert!(occupant_ids.contains(&"session-464ad7ab".to_owned()));
    assert!(occupant_ids.contains(&"superpowers:code-reviewer".to_owned()));
}

#[tokio::test]
async fn refuses_a_report_from_a_web_page_as_text_or_for_a_foreign_host() {
    let office = TestOffice::start(FakeGithub::start().await.endpoints());

    let from_page = office
        .send(activity_request(
            &stop(),
            OFFICE_HOST,
            "application/json",
            Some("https://attacker.example"),
        ))
        .await;
    let as_text = office
        .send(activity_request(&stop(), OFFICE_HOST, "text/plain", None))
        .await;
    let foreign = office
        .send(activity_request(&stop(), FOREIGN_HOST, "application/json", None))
        .await;

    assert_eq!(from_page.status, StatusCode::FORBIDDEN);
    assert_eq!(as_text.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(foreign.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn rejects_a_report_the_office_cannot_read() {
    let office = TestOffice::start(FakeGithub::start().await.endpoints());

    let missing_tool = report(
        &office,
        json!({ "hook_event_name": "PreToolUse", "session_id": SESSION_ID }),
    )
    .await;
    let empty_session = report(&office, json!({ "hook_event_name": "Stop", "session_id": "" })).await;

    assert_eq!(missing_tool.status, StatusCode::BAD_REQUEST);
    assert_eq!(empty_session.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn still_asks_for_a_sign_in_on_every_other_route() {
    let office = TestOffice::start(FakeGithub::start().await.endpoints());

    let messages = office
        .post_json(&format!("{API}/messages"), &json!({ "text": "Hello PM" }), OFFICE_HOST)
        .await;
    let read_activity = office.get(&format!("{API}/activity"), None).await;

    assert_eq!(messages.status, StatusCode::UNAUTHORIZED);
    assert_eq!(read_activity.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn brings_a_session_conversation_back_after_a_restart() {
    let github = FakeGithub::start().await;
    let directory = tempfile::tempdir().unwrap();
    let database_file = directory.path().join("agent-office.db");
    let before = TestOffice::start_over_file(&database_file, github.endpoints());
    let session = before.sign_in("member-code").await;
    report(
        &before,
        json!({ "hook_event_name": "UserPromptSubmit", "session_id": SESSION_ID, "prompt": "Fix the labels" }),
    )
    .await;
    tokio::task::yield_now().await;

    let after = TestOffice::start_over_file(&database_file, github.endpoints());

    let request = Request::get(format!("{API}/events"))
        .header(header::HOST, OFFICE_HOST)
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", session["accessToken"].as_str().unwrap()),
        )
        .body(Body::empty())
        .unwrap();
    let mut stream = after.send_raw(request).await;
    let frame = stream.body_mut().frame().await.unwrap().unwrap().into_data().unwrap();
    let restored: Value =
        serde_json::from_str(String::from_utf8_lossy(&frame).trim().trim_start_matches("data: ")).unwrap();
    assert_eq!(
        restored,
        json!({
            "type": "chat.restored",
            "messages": [{
                "type": "chat.message", "actorId": "session-464ad7ab", "text": "Fix the labels",
                "conversationId": "session-464ad7ab"
            }]
        })
    );
}

#[tokio::test]
async fn serves_an_image_sent_with_a_prompt_by_its_hash_and_nothing_else() {
    let github = FakeGithub::start().await;
    let (office, authorization) = signed_in_office(&github).await;
    report(
        &office,
        json!({
            "hook_event_name": "UserPromptSubmit", "session_id": SESSION_ID, "prompt": "Here it is",
            "prompt_images": [{ "mediaType": "image/png", "data": "c2NyZWVu" }]
        }),
    )
    .await;
    let image_id = "5a07a45c8f6cd4b80b2b2d6f5ba9a3c3f8f4c2c41e7d70c3c7e98e5ef5e2b67a.png";
    let hash = sha256_hex(b"screen");

    let image = office
        .get(&format!("{API}/images/{hash}.png"), Some(&authorization))
        .await;
    let missing = office
        .get(&format!("{API}/images/{image_id}"), Some(&authorization))
        .await;
    let not_a_hash = office
        .get(&format!("{API}/images/screen.png"), Some(&authorization))
        .await;

    assert_eq!((image.status, image.text.as_str()), (StatusCode::OK, "screen"));
    assert_eq!(missing.status, StatusCode::NOT_FOUND);
    assert_eq!(not_a_hash.status, StatusCode::NOT_FOUND);
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest;

    hex::encode(sha2::Sha256::digest(bytes))
}
