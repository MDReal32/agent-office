use reqwest::Client;
use serde_json::{Value, json};
use tokio::sync::OnceCell;

use super::constants::{HISTORY_PAGE, SUPPRESS_EMBEDS, SUPPRESS_NOTIFICATIONS};
use super::discord_client::DiscordClient;
use super::discord_message::DiscordMessage;
use super::read_text::read_text;
use super::send_error::SendError;
use crate::history::chat_image::ChatImage;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::owner::owner_message::OwnerMessage;

/// What the coordinator's bot says to the owner, in direct messages and under the ideas.
#[derive(Debug)]
pub struct DiscordApi {
    pub client: DiscordClient,
    pub settings: DiscordSettings,
    direct_channel: OnceCell<String>,
}

impl DiscordApi {
    pub fn new(http: Client, address: &str, settings: DiscordSettings) -> Self {
        Self {
            client: DiscordClient::new(http, address, &settings.coordinator_token),
            settings,
            direct_channel: OnceCell::new(),
        }
    }

    /// The channel of the owner's direct messages with the bot.
    pub async fn direct_channel(&self) -> Result<&str, SendError> {
        self.direct_channel
            .get_or_try_init(async || {
                let body = json!({ "recipient_id": self.settings.owner_id });

                read_text(&self.client.post("/users/@me/channels", &body).await?, "id")
            })
            .await
            .map(String::as_str)
    }

    /// The messages after `seen`, the oldest first, at most a page of them.
    pub async fn messages_after(&self, channel_id: &str, seen: u64) -> Result<Vec<DiscordMessage>, SendError> {
        let path = format!("/channels/{channel_id}/messages?after={seen}&limit={HISTORY_PAGE}");
        let mut messages: Vec<DiscordMessage> = serde_json::from_value(self.client.get(&path).await?)
            .map_err(|error| SendError::Unreachable(error.to_string()))?;
        messages.sort_by_key(|message| message.id.parse::<u64>().unwrap_or_default());

        Ok(messages)
    }

    /// Sends a message for the owner with its pictures, and answers its id.
    pub async fn send(
        &self,
        channel_id: &str,
        message: &OwnerMessage,
        pictures: &[ChatImage],
    ) -> Result<String, SendError> {
        if pictures.is_empty() {
            return self
                .send_text(channel_id, &message.text, &message.nonce(), message.is_silent())
                .await;
        }
        let body = self.write_body(&message.text, &message.nonce(), message.is_silent());
        let path = format!("/channels/{channel_id}/messages");

        read_text(&self.client.post_with_pictures(&path, body, pictures).await?, "id")
    }

    /// Sends a message of text alone and answers its id.
    pub async fn send_text(
        &self,
        channel_id: &str,
        text: &str,
        nonce: &str,
        is_silent: bool,
    ) -> Result<String, SendError> {
        let body = self.write_body(text, nonce, is_silent);
        let path = format!("/channels/{channel_id}/messages");

        read_text(&self.client.post(&path, &body).await?, "id")
    }

    /// Shows the owner that the bot is writing to them, for some seconds or until it did.
    pub async fn type_to_owner(&self) -> Result<(), SendError> {
        let path = format!("/channels/{}/typing", self.direct_channel().await?);

        self.client.post(&path, &json!({})).await.map(|_| ())
    }

    /// Changes the text of a message the bot sent.
    pub async fn edit(&self, channel_id: &str, message_id: &str, text: &str) -> Result<(), SendError> {
        let body = json!({
            "content": self.hide_tokens(text),
            "allowed_mentions": { "parse": [] },
            "flags": SUPPRESS_EMBEDS
        });
        let path = format!("/channels/{channel_id}/messages/{message_id}");

        self.client.patch(&path, &body).await.map(|_| ())
    }

    /// Discord drops a second message with the same nonce, so one whose answer got lost can be sent
    /// again.
    fn write_body(&self, text: &str, nonce: &str, is_silent: bool) -> Value {
        let sound = if is_silent { SUPPRESS_NOTIFICATIONS } else { 0 };

        json!({
            "content": self.hide_tokens(text),
            "nonce": nonce,
            "enforce_nonce": true,
            "allowed_mentions": { "parse": [] },
            "flags": SUPPRESS_EMBEDS | sound
        })
    }

    pub fn hide_tokens(&self, text: &str) -> String {
        text.replace(&self.settings.coordinator_token, "[hidden]")
            .replace(&self.settings.manager_token, "[hidden]")
    }
}
