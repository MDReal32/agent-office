use std::fmt::{self, Debug, Formatter};

/// The office's Discord bot, the server it keeps and the only person it listens to.
#[derive(Clone, PartialEq, Eq)]
pub struct DiscordSettings {
    pub owner_id: String,
    pub server_id: String,
    pub coordinator_token: String,
}

impl Debug for DiscordSettings {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("DiscordSettings").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::DiscordSettings;

    #[test]
    fn never_shows_the_token() {
        let settings = DiscordSettings {
            owner_id: "42".to_owned(),
            server_id: "7".to_owned(),
            coordinator_token: "secret-one".to_owned(),
        };

        assert!(!format!("{settings:?}").contains("secret"));
    }
}
