use super::claude_credential::ClaudeCredential;
use super::discord_settings::DiscordSettings;

/// The office's settings once checked, with the defaults filled in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficeSettings {
    pub office_url: String,
    pub github_host: String,
    pub github_client_id: Option<String>,
    pub github_client_secret: Option<String>,
    pub claude_credential: ClaudeCredential,
    pub claude_token: Option<String>,
    pub discord: Option<DiscordSettings>,
}
