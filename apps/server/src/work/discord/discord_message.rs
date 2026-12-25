use serde::Deserialize;

use super::discord_author::DiscordAuthor;
use super::discord_settings::DiscordSettings;

const PLAIN_MESSAGE: u64 = 0;
const REPLY: u64 = 19;

/// A message as Discord tells of it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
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
    #[serde(rename = "type", default)]
    pub kind: u64,
}

impl DiscordMessage {
    /// Whether the owner wrote it themselves, to the bot alone or in the channel set for it.
    pub fn is_from_owner(&self, settings: &DiscordSettings) -> bool {
        let is_heard = self.guild_id.is_none() || settings.channel_id.as_ref() == Some(&self.channel_id);

        self.author.id == settings.owner_id
            && !self.author.bot
            && self.webhook_id.is_none()
            && matches!(self.kind, PLAIN_MESSAGE | REPLY)
            && is_heard
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::DiscordMessage;
    use crate::work::discord::discord_settings::DiscordSettings;

    fn is_heard(changes: Value) -> bool {
        let settings = DiscordSettings {
            token: "the-token".to_owned(),
            owner_id: "42".to_owned(),
            channel_id: Some("7".to_owned()),
        };
        let mut message = json!({
            "id": "100", "channel_id": "5", "author": { "id": "42" }, "content": "status", "type": 0
        });
        for (name, value) in changes.as_object().unwrap() {
            message[name] = value.clone();
        }

        serde_json::from_value::<DiscordMessage>(message)
            .unwrap()
            .is_from_owner(&settings)
    }

    #[test]
    fn hears_only_the_owner_and_only_where_it_was_told_to() {
        assert!(is_heard(json!({})));
        assert!(is_heard(json!({ "type": 19 })));
        assert!(is_heard(json!({ "guild_id": "1", "channel_id": "7" })));

        assert!(!is_heard(json!({ "author": { "id": "43" } })));
        assert!(!is_heard(json!({ "author": { "id": "42", "bot": true } })));
        assert!(!is_heard(json!({ "webhook_id": "9" })));
        assert!(!is_heard(json!({ "type": 7 })));
        assert!(!is_heard(json!({ "guild_id": "1", "channel_id": "8" })));
    }
}
