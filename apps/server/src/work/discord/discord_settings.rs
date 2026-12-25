use std::fmt::{self, Debug, Formatter};

use super::constants::{CHANNEL_VARIABLE, OWNER_VARIABLE, TOKEN_VARIABLE};
use crate::work::secrets::secret_reader_service::SecretReaderService;

/// The bot and the only person it listens to.
#[derive(Clone, PartialEq, Eq)]
pub struct DiscordSettings {
    pub token: String,
    pub owner_id: String,
    pub channel_id: Option<String>,
}

impl DiscordSettings {
    /// What the environment or the workspace's `.env` says, or None when there is no bot.
    pub async fn read(secrets: &SecretReaderService) -> Option<Self> {
        let token = secrets.read(TOKEN_VARIABLE).await?;
        let Some(owner_id) = secrets.read(OWNER_VARIABLE).await.filter(|id| is_id(id)) else {
            tracing::error!("the Discord bot stays off: {OWNER_VARIABLE} isn't set to a Discord user's id");
            return None;
        };
        let channel_id = secrets.read(CHANNEL_VARIABLE).await;
        if channel_id.as_deref().is_some_and(|id| !is_id(id)) {
            tracing::error!("{CHANNEL_VARIABLE} isn't a Discord channel's id, so the bot uses direct messages");
        }

        Some(Self {
            token,
            owner_id,
            channel_id: channel_id.filter(|id| is_id(id)),
        })
    }
}

impl Debug for DiscordSettings {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DiscordSettings")
            .field("token", &"[hidden]")
            .finish_non_exhaustive()
    }
}

fn is_id(text: &str) -> bool {
    text.parse::<u64>().is_ok_and(|id| id > 0)
}

#[cfg(test)]
mod tests {
    use super::DiscordSettings;

    #[test]
    fn never_shows_the_token() {
        let settings = DiscordSettings {
            token: "the-token".to_owned(),
            owner_id: "42".to_owned(),
            channel_id: None,
        };

        assert!(!format!("{settings:?}").contains("the-token"));
    }
}
