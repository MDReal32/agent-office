use std::time::Duration;

use reqwest::multipart::{Form, Part};
use reqwest::{Client, Method, RequestBuilder, Response, StatusCode, header};
use serde_json::{Value, json};

use super::constants::{ALREADY_THERE, ANSWER_TIMEOUT, DELETED, DISCORD_USER_AGENT, UNREASONED_WAIT};
use super::find_error_detail::find_error_detail;
use super::pictures::constants::UPLOAD_TIMEOUT;
use super::read_text::read_text;
use super::send_error::SendError;
use crate::history::chat_image::ChatImage;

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

    /// Posts a message that brings pictures.
    pub async fn post_with_pictures(
        &self,
        path: &str,
        mut body: Value,
        pictures: &[ChatImage],
    ) -> Result<Value, SendError> {
        let name =
            |index: usize, picture: &ChatImage| format!("picture-{}.{}", index + 1, picture.media_type.extension());
        body["attachments"] = pictures
            .iter()
            .enumerate()
            .map(|(index, picture)| json!({ "id": index, "filename": name(index, picture) }))
            .collect();
        let mut form = Form::new().text("payload_json", body.to_string());
        for (index, picture) in pictures.iter().enumerate() {
            let part = Part::bytes(picture.bytes.clone())
                .file_name(name(index, picture))
                .mime_str(picture.media_type.as_str())
                .map_err(|error| SendError::Refused(error.to_string()))?;
            form = form.part(format!("files[{index}]"), part);
        }
        let request = self.request(Method::POST, path).timeout(UPLOAD_TIMEOUT).multipart(form);

        self.ask(request).await
    }

    /// Fetches a file by the address Discord gave, which works without the token.
    pub async fn download(&self, address: &str, limit: usize) -> Result<Vec<u8>, SendError> {
        let unreachable = |error: reqwest::Error| SendError::Unreachable(error.without_url().to_string());
        let response = self.http.get(address).timeout(ANSWER_TIMEOUT).send().await;
        let mut response = response.and_then(Response::error_for_status).map_err(unreachable)?;
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(unreachable)? {
            bytes.extend_from_slice(&chunk);
            if bytes.len() > limit {
                return Err(SendError::Refused("it is too large".to_owned()));
            }
        }

        Ok(bytes)
    }

    pub async fn patch(&self, path: &str, body: &Value) -> Result<Value, SendError> {
        self.ask(self.request(Method::PATCH, path).json(body)).await
    }

    /// Deletes what the path names. Discord answers a channel's delete with the channel, and a role's with
    /// no body, which reads as null.
    pub async fn delete(&self, path: &str) -> Result<Value, SendError> {
        self.ask(self.request(Method::DELETE, path)).await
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
        if answer["code"] == ALREADY_THERE {
            return Err(SendError::AlreadyThere);
        }
        let said = find_error_detail(&answer["errors"]).or_else(|| answer["message"].as_str());
        let reason = format!("Discord answered {status}: {}", said.unwrap_or("no reason given"));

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
