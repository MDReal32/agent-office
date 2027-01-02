use url::Url;

use super::constants::GITHUB_CALLBACK_PATH;
use super::entrance::Entrance;
use super::github_app::GithubApp;
use crate::settings::office_settings::OfficeSettings;

/// Answers None while the GitHub App or who may enter isn't configured. GitHub sends
/// people back to the office's own address, where it serves the page.
pub fn find_github_app(entrance: Option<Entrance>, settings: &OfficeSettings) -> Option<GithubApp> {
    let entrance = entrance?;
    let client_id = settings.github_client_id.as_ref()?;
    let client_secret = settings.github_client_secret.as_ref()?;
    let redirect_uri = Url::parse(&settings.office_url).ok()?.join(GITHUB_CALLBACK_PATH).ok()?;

    Some(GithubApp {
        entrance,
        client_id: client_id.clone(),
        client_secret: client_secret.clone(),
        redirect_uri: redirect_uri.to_string(),
    })
}
