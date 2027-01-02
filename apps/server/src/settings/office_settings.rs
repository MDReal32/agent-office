use super::claude_credential::ClaudeCredential;
use super::discord_settings::DiscordSettings;

/// The office's settings once checked, with the defaults filled in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficeSettings {
    pub office_url: String,
    /// Where the office answers besides `office_url`, in the local network. They are found at each start
    /// and never saved.
    pub network_urls: Vec<String>,
    pub github_host: String,
    pub github_client_id: Option<String>,
    pub github_client_secret: Option<String>,
    pub claude_credential: ClaudeCredential,
    pub claude_token: Option<String>,
    pub discord: Option<DiscordSettings>,
}

impl OfficeSettings {
    /// Every address the office's page and API are at, without the loopback ones it always has.
    pub fn urls(&self) -> impl Iterator<Item = &str> {
        std::iter::once(&self.office_url)
            .chain(&self.network_urls)
            .map(String::as_str)
    }
}
