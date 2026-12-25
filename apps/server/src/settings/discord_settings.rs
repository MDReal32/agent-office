use std::fmt::{self, Debug, Formatter};

/// The office's two Discord bots, the server they run and the only person they listen to.
#[derive(Clone, PartialEq, Eq)]
pub struct DiscordSettings {
    pub owner_id: String,
    pub server_id: String,
    /// The bot that talks with the owner.
    pub coordinator_token: String,
    /// The silent bot that keeps the server's channels, roles and profiles.
    pub manager_token: String,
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
    fn never_shows_the_tokens() {
        let settings = DiscordSettings {
            owner_id: "42".to_owned(),
            server_id: "7".to_owned(),
            coordinator_token: "secret-one".to_owned(),
            manager_token: "secret-two".to_owned(),
        };

        assert!(!format!("{settings:?}").contains("secret"));
    }
}
