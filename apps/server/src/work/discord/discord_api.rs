use reqwest::Client;
use serde_json::json;
use tokio::sync::OnceCell;

use super::constants::{HISTORY_PAGE, SUPPRESS_EMBEDS, SUPPRESS_NOTIFICATIONS};
use super::discord_client::DiscordClient;
use super::discord_message::DiscordMessage;
use super::read_text::read_text;
use super::send_error::SendError;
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

    pub async fn send(&self, channel_id: &str, message: &OwnerMessage) -> Result<String, SendError> {
        self.send_text(channel_id, &message.text, &message.nonce(), message.is_silent())
            .await
    }

    /// Sends a message and answers its id. Discord drops a second one with the same nonce, so a
    /// message whose answer got lost can be sent again.
    pub async fn send_text(
        &self,
        channel_id: &str,
        text: &str,
        nonce: &str,
        is_silent: bool,
    ) -> Result<String, SendError> {
        let sound = if is_silent { SUPPRESS_NOTIFICATIONS } else { 0 };
        let body = json!({
            "content": self.hide_tokens(text),
            "nonce": nonce,
            "enforce_nonce": true,
            "allowed_mentions": { "parse": [] },
            "flags": SUPPRESS_EMBEDS | sound
        });

        read_text(
            &self
                .client
                .post(&format!("/channels/{channel_id}/messages"), &body)
                .await?,
            "id",
        )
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

    pub fn hide_tokens(&self, text: &str) -> String {
        text.replace(&self.settings.coordinator_token, "[hidden]")
            .replace(&self.settings.manager_token, "[hidden]")
    }
}
