use url::Url;

use super::constants::GITHUB_CALLBACK_PATH;
use super::github_app::GithubApp;
use crate::settings::office_settings::OfficeSettings;

/// Answers None while the GitHub App or the workspace's organization isn't configured. GitHub sends
/// people back to the office's own address, where it serves the page.
pub fn find_github_app(github_org: Option<&str>, settings: &OfficeSettings) -> Option<GithubApp> {
    let github_org = github_org?;
    let client_id = settings.github_client_id.as_ref()?;
    let client_secret = settings.github_client_secret.as_ref()?;
    let redirect_uri = Url::parse(&settings.office_url).ok()?.join(GITHUB_CALLBACK_PATH).ok()?;

    Some(GithubApp {
        github_org: github_org.to_owned(),
        client_id: client_id.clone(),
        client_secret: client_secret.clone(),
        redirect_uri: redirect_uri.to_string(),
    })
}
