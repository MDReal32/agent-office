use serde::{Deserialize, Serialize};

use super::discord_author::DiscordAuthor;
use super::message_reference::MessageReference;
use super::pictures::attachment::Attachment;
use crate::settings::discord_settings::DiscordSettings;

const PLAIN_MESSAGE: u64 = 0;
const REPLY: u64 = 19;

/// A message as Discord tells of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscordMessage {
    pub id: String,
    pub channel_id: String,
    /// Missing in direct messages.
    #[serde(default)]
    pub guild_id: Option<String>,
    pub author: DiscordAuthor,
    #[serde(default)]
    pub webhook_id: Option<String>,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub attachments: Vec<Attachment>,
    /// The people and bots it tags.
    #[serde(default)]
    pub mentions: Vec<DiscordAuthor>,
    #[serde(default)]
    pub message_reference: Option<MessageReference>,
    #[serde(rename = "type", default)]
    pub kind: u64,
}

impl DiscordMessage {
    /// Whether the owner wrote it themselves.
    pub fn is_from_owner(&self, settings: &DiscordSettings) -> bool {
        self.author.id == settings.owner_id
            && !self.author.bot
            && self.webhook_id.is_none()
            && matches!(self.kind, PLAIN_MESSAGE | REPLY)
    }

    /// Whether it was written to the bot alone.
    pub fn is_direct(&self) -> bool {
        self.guild_id.is_none()
    }

    /// The id of the message it replies to.
    pub fn replies_to(&self) -> Option<&str> {
        self.message_reference.as_ref()?.message_id.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::DiscordMessage;
    use crate::settings::discord_settings::DiscordSettings;

    fn is_heard(changes: Value) -> bool {
        let settings = DiscordSettings {
            owner_id: "42".to_owned(),
            server_id: "7".to_owned(),
            coordinator_token: "the-token".to_owned(),
            manager_token: "the-other-token".to_owned(),
        };
        let mut message = json!({
            "id": "100", "channel_id": "5", "author": { "id": "42" }, "content": "status", "type": 0
        });
        for (name, value) in changes.as_object().unwrap() {
            message[name] = value.clone();
        }

        let message: DiscordMessage = serde_json::from_value(message).unwrap();

        message.is_direct() && message.is_from_owner(&settings)
    }

    #[test]
    fn hears_only_the_owner_and_only_in_direct_messages() {
        assert!(is_heard(json!({})));
        assert!(is_heard(json!({ "type": 19 })));

        assert!(!is_heard(json!({ "author": { "id": "43" } })));
        assert!(!is_heard(json!({ "author": { "id": "42", "bot": true } })));
        assert!(!is_heard(json!({ "webhook_id": "9" })));
        assert!(!is_heard(json!({ "type": 7 })));
        assert!(!is_heard(json!({ "guild_id": "1" })));
    }
}
