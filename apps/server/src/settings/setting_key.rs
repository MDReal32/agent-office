/// A setting setup saves, under its name in the database's `settings` table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SettingKey {
    OfficeUrl,
    GithubHost,
    GithubClientId,
    GithubClientSecret,
    ClaudeCredential,
    ClaudeToken,
    DiscordOwnerId,
    DiscordServerId,
    DiscordCoordinatorToken,
    DiscordManagerToken,
}

impl SettingKey {
    pub const ALL: [SettingKey; 10] = [
        SettingKey::OfficeUrl,
        SettingKey::GithubHost,
        SettingKey::GithubClientId,
        SettingKey::GithubClientSecret,
        SettingKey::ClaudeCredential,
        SettingKey::ClaudeToken,
        SettingKey::DiscordOwnerId,
        SettingKey::DiscordServerId,
        SettingKey::DiscordCoordinatorToken,
        SettingKey::DiscordManagerToken,
    ];

    pub const DISCORD: [SettingKey; 4] = [
        SettingKey::DiscordOwnerId,
        SettingKey::DiscordServerId,
        SettingKey::DiscordCoordinatorToken,
        SettingKey::DiscordManagerToken,
    ];

    pub fn name(self) -> &'static str {
        match self {
            SettingKey::OfficeUrl => "office_url",
            SettingKey::GithubHost => "github_host",
            SettingKey::GithubClientId => "github_client_id",
            SettingKey::GithubClientSecret => "github_client_secret",
            SettingKey::ClaudeCredential => "claude_credential",
            SettingKey::ClaudeToken => "claude_token",
            SettingKey::DiscordOwnerId => "discord_owner_id",
            SettingKey::DiscordServerId => "discord_server_id",
            SettingKey::DiscordCoordinatorToken => "discord_coordinator_token",
            SettingKey::DiscordManagerToken => "discord_manager_token",
        }
    }

    /// The environment variable that overrides the saved setting, for a server deployment. It carries
    /// the office's own prefix, so it never collides with the workspace's own settings of the same kind.
    /// Discord's are only ever saved, never read from the environment.
    pub fn override_variable(self) -> Option<&'static str> {
        match self {
            SettingKey::OfficeUrl => Some("AGENT_OFFICE_URL"),
            SettingKey::GithubHost => Some("AGENT_OFFICE_GITHUB_HOST"),
            SettingKey::GithubClientId => Some("AGENT_OFFICE_GITHUB_CLIENT_ID"),
            SettingKey::GithubClientSecret => Some("AGENT_OFFICE_GITHUB_CLIENT_SECRET"),
            SettingKey::ClaudeCredential
            | SettingKey::DiscordOwnerId
            | SettingKey::DiscordServerId
            | SettingKey::DiscordCoordinatorToken
            | SettingKey::DiscordManagerToken => None,
            SettingKey::ClaudeToken => Some("AGENT_OFFICE_CLAUDE_TOKEN"),
        }
    }

    /// How the settings check names it, as the Nest server did.
    pub fn field(self) -> &'static str {
        match self {
            SettingKey::OfficeUrl => "officeUrl",
            SettingKey::GithubHost => "githubHost",
            SettingKey::GithubClientId => "githubClientId",
            SettingKey::GithubClientSecret => "githubClientSecret",
            SettingKey::ClaudeCredential => "claudeCredential",
            SettingKey::ClaudeToken => "claudeToken",
            SettingKey::DiscordOwnerId => "discordOwnerId",
            SettingKey::DiscordServerId => "discordServerId",
            SettingKey::DiscordCoordinatorToken => "discordCoordinatorToken",
            SettingKey::DiscordManagerToken => "discordManagerToken",
        }
    }
}
