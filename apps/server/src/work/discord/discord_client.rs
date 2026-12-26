use std::time::Duration;

use reqwest::{Client, Method, RequestBuilder, StatusCode, header};
use serde_json::{Value, json};

use super::constants::{ANSWER_TIMEOUT, DELETED, DISCORD_USER_AGENT, UNREASONED_WAIT};
use super::read_text::read_text;
use super::send_error::SendError;

/// Asks Discord as one bot. The token stays in here.
pub struct DiscordClient {
    http: Client,
    address: String,
    token: String,
}

impl DiscordClient {
    pub fn new(http: Client, address: &str, token: &str) -> Self {
        Self {
            http,
            address: address.to_owned(),
            token: token.to_owned(),
        }
    }

    pub async fn get(&self, path: &str) -> Result<Value, SendError> {
        self.ask(self.request(Method::GET, path)).await
    }

    pub async fn post(&self, path: &str, body: &Value) -> Result<Value, SendError> {
        self.ask(self.request(Method::POST, path).json(body)).await
    }

    pub async fn put(&self, path: &str) -> Result<Value, SendError> {
        let request = self.request(Method::PUT, path).header(header::CONTENT_LENGTH, 0);

        self.ask(request).await
    }

    pub async fn patch(&self, path: &str, body: &Value) -> Result<Value, SendError> {
        self.ask(self.request(Method::PATCH, path).json(body)).await
    }

    pub async fn gateway_url(&self) -> Result<String, SendError> {
        read_text(&self.get("/gateway/bot").await?, "url")
    }

    /// What opens a new gateway session.
    pub fn identify(&self, intents: u64) -> Value {
        json!({
            "token": self.token,
            "intents": intents,
            "properties": {
                "os": std::env::consts::OS,
                "browser": "agent-office",
                "device": "agent-office"
            }
        })
    }

    /// What takes a gateway session up again.
    pub fn resume(&self, session_id: &str, sequence: Option<u64>) -> Value {
        json!({ "token": self.token, "session_id": session_id, "seq": sequence })
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.http
            .request(method, format!("{}{path}", self.address))
            .timeout(ANSWER_TIMEOUT)
            .header(header::AUTHORIZATION, format!("Bot {}", self.token))
            .header(header::USER_AGENT, DISCORD_USER_AGENT)
    }

    async fn ask(&self, request: RequestBuilder) -> Result<Value, SendError> {
        let response = request
            .send()
            .await
            .map_err(|error| SendError::Unreachable(error.without_url().to_string()))?;
        let status = response.status();
        let answer: Value = response.json().await.unwrap_or_default();
        if status.is_success() {
            return Ok(answer);
        }
        if answer["code"].as_u64().is_some_and(|code| DELETED.contains(&code)) {
            return Err(SendError::Gone);
        }
        let reason = format!(
            "Discord answered {status}: {}",
            answer["message"].as_str().unwrap_or("no reason given")
        );

        Err(match status {
            StatusCode::TOO_MANY_REQUESTS => SendError::NotBefore {
                wait: answer["retry_after"]
                    .as_f64()
                    .and_then(|seconds| Duration::try_from_secs_f64(seconds).ok())
                    .unwrap_or(UNREASONED_WAIT),
                reason,
            },
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN | StatusCode::NOT_FOUND => SendError::Forbidden(reason),
            StatusCode::BAD_REQUEST => SendError::Refused(reason),
            _ => SendError::Unreachable(reason),
        })
    }
}

impl std::fmt::Debug for DiscordClient {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DiscordClient")
            .field("address", &self.address)
            .finish_non_exhaustive()
    }
}
