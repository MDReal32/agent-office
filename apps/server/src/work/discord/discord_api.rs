use reqwest::Client;
use serde_json::{Value, json};
use tokio::sync::OnceCell;

use super::constants::{HISTORY_PAGE, SUPPRESS_EMBEDS, SUPPRESS_NOTIFICATIONS};
use super::discord_client::DiscordClient;
use super::discord_message::DiscordMessage;
use super::owner_channel::OwnerChannel;
use super::read_text::read_text;
use super::send_error::SendError;
use crate::history::chat_image::ChatImage;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::owner::owner_message::OwnerMessage;

/// What the coordinator's bot says to the owner, in direct messages, in the channels and under the ideas.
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

    /// Sends a message for the owner with its pictures, and answers its id. In a channel it tags them and
    /// makes a sound only when it calls them.
    pub async fn send(
        &self,
        channel: &OwnerChannel,
        message: &OwnerMessage,
        pictures: &[ChatImage],
    ) -> Result<String, SendError> {
        let is_call = message.is_call() && !channel.is_direct;
        let is_silent = if channel.is_direct { message.is_echo() } else { !is_call };
        let mut body = self.write_body(&message.text, &message.nonce(), is_silent);
        if is_call {
            let owner_id = &self.settings.owner_id;
            body["content"] = json!(format!("<@{owner_id}> {}", self.hide_token(&message.text)));
            body["allowed_mentions"]["users"] = json!([owner_id]);
        }
        let path = format!("/channels/{}/messages", channel.id);
        if pictures.is_empty() {
            return read_text(&self.client.post(&path, &body).await?, "id");
        }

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
    pub async fn show_typing(&self, channel_id: &str) -> Result<(), SendError> {
        let path = format!("/channels/{channel_id}/typing");

        self.client.post(&path, &json!({})).await.map(|_| ())
    }

    /// Changes the text of a message the bot sent.
    pub async fn edit(&self, channel_id: &str, message_id: &str, text: &str) -> Result<(), SendError> {
        let body = json!({
            "content": self.hide_token(text),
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
            "content": self.hide_token(text),
            "nonce": nonce,
            "enforce_nonce": true,
            "allowed_mentions": { "parse": [] },
            "flags": SUPPRESS_EMBEDS | sound
        })
    }

    pub fn hide_token(&self, text: &str) -> String {
        text.replace(&self.settings.coordinator_token, "[hidden]")
    }
}
