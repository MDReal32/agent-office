use std::path::Path;
use std::time::Duration;

use agent_office::events::office_event::OfficeEvent;
use axum::http::{Method, StatusCode};
use serde_json::Value;
use tokio::sync::broadcast;

use super::constants::{API, TEST_WORKSPACE};
use super::fake_github::FakeGithub;
use super::test_office::TestOffice;

/// The office with a founder signed in, and every event published since.
pub struct ChatOffice {
    pub office: TestOffice,
    pub authorization: String,
    pub events: broadcast::Receiver<OfficeEvent>,
    _github: FakeGithub,
}

impl ChatOffice {
    pub async fn start() -> Self {
        Self::start_in_workspace(Path::new(TEST_WORKSPACE)).await
    }

    pub async fn start_in_workspace(workspace_root: &Path) -> Self {
        let github = FakeGithub::start().await;
        let office = TestOffice::start_in_workspace(workspace_root, github.endpoints());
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

    pub async fn send(&self, message: Value) -> (StatusCode, Value) {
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
    pub async fn next_event(&mut self, matches: impl Fn(&OfficeEvent) -> bool) -> OfficeEvent {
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

    pub async fn chat_message_from(&mut self, actor_id: &str) -> Value {
        let event = self
            .next_event(|event| matches!(event, OfficeEvent::ChatMessage(message) if message.actor_id == actor_id))
            .await;

        serde_json::to_value(event).unwrap()
    }
}
