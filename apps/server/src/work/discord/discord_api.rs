use std::time::Duration;

use reqwest::{Client, Method, RequestBuilder, StatusCode, header};
use serde_json::{Value, json};
use tokio::sync::OnceCell;

use super::constants::{
    ANSWER_TIMEOUT, DISCORD_USER_AGENT, FORBIDDEN_WAIT, HISTORY_PAGE, SUPPRESS_EMBEDS, UNKNOWN_MESSAGE,
};
use super::discord_message::DiscordMessage;
use super::discord_settings::DiscordSettings;
use super::send_error::SendError;

/// The few of Discord's routes the office uses.
#[derive(Debug)]
pub struct DiscordApi {
    pub http: Client,
    pub address: String,
    pub settings: DiscordSettings,
    pub direct_channel: OnceCell<String>,
}

impl DiscordApi {
    pub async fn gateway_url(&self) -> Result<String, SendError> {
        let answer = self.ask(self.request(Method::GET, "/gateway/bot")).await?;

        read_text(&answer, "url")
    }

    /// The channel of the owner's direct messages with the bot.
    pub async fn direct_channel(&self) -> Result<&str, SendError> {
        self.direct_channel
            .get_or_try_init(async || {
                let request = self
                    .request(Method::POST, "/users/@me/channels")
                    .json(&json!({ "recipient_id": self.settings.owner_id }));

                read_text(&self.ask(request).await?, "id")
            })
            .await
            .map(String::as_str)
    }

    /// The messages after `seen`, the oldest first, at most a page of them.
    pub async fn messages_after(&self, channel_id: &str, seen: u64) -> Result<Vec<DiscordMessage>, SendError> {
        let path = format!("/channels/{channel_id}/messages?after={seen}&limit={HISTORY_PAGE}");
        let answer = self.ask(self.request(Method::GET, &path)).await?;
        let mut messages: Vec<DiscordMessage> =
            serde_json::from_value(answer).map_err(|error| SendError::Unreachable(error.to_string()))?;
        messages.sort_by_key(|message| message.id.parse::<u64>().unwrap_or_default());

        Ok(messages)
    }

    /// Sends a text once and answers the message's id: Discord takes a second one with the same `nonce`
    /// within a few minutes for the first.
    pub async fn send(&self, channel_id: &str, nonce: &str, text: &str) -> Result<String, SendError> {
        let request = self
            .request(Method::POST, &format!("/channels/{channel_id}/messages"))
            .json(&json!({
                "content": self.hide_token(text),
                "nonce": nonce,
                "enforce_nonce": true,
                "allowed_mentions": { "parse": [] },
                "flags": SUPPRESS_EMBEDS
            }));

        read_text(&self.ask(request).await?, "id")
    }

    /// Changes the text of a message the bot sent.
    pub async fn edit(&self, channel_id: &str, message_id: &str, text: &str) -> Result<(), SendError> {
        let request = self
            .request(Method::PATCH, &format!("/channels/{channel_id}/messages/{message_id}"))
            .json(&json!({
                "content": self.hide_token(text),
                "allowed_mentions": { "parse": [] },
                "flags": SUPPRESS_EMBEDS
            }));

        self.ask(request).await.map(|_| ())
    }

    fn hide_token(&self, text: &str) -> String {
        text.replace(&self.settings.token, "[hidden]")
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.http
            .request(method, format!("{}{path}", self.address))
            .timeout(ANSWER_TIMEOUT)
            .header(header::AUTHORIZATION, format!("Bot {}", self.settings.token))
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
        if answer["code"].as_u64() == Some(UNKNOWN_MESSAGE) {
            return Err(SendError::Gone);
        }
        let reason = format!(
            "Discord answered {status}: {}",
            answer["message"].as_str().unwrap_or("no reason given")
        );

        Err(match status {
            StatusCode::TOO_MANY_REQUESTS => SendError::NotBefore {
                wait: Duration::try_from_secs_f64(answer["retry_after"].as_f64().unwrap_or(5.0))
                    .unwrap_or(FORBIDDEN_WAIT),
                reason,
            },
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN | StatusCode::NOT_FOUND => SendError::NotBefore {
                wait: FORBIDDEN_WAIT,
                reason,
            },
            StatusCode::BAD_REQUEST => SendError::Refused(reason),
            _ => SendError::Unreachable(reason),
        })
    }
}

fn read_text(answer: &Value, name: &str) -> Result<String, SendError> {
    answer[name]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| SendError::Unreachable(format!("Discord's answer has no {name}")))
}
