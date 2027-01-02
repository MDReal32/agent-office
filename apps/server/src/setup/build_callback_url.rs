use url::Url;

use crate::github::constants::GITHUB_CALLBACK_PATH;

/// Where GitHub sends people back to in the office at `office_url`.
pub fn build_callback_url(office_url: &str) -> String {
    Url::parse(office_url)
        .and_then(|url| url.join(GITHUB_CALLBACK_PATH))
        .map_or_else(|_| format!("{office_url}{GITHUB_CALLBACK_PATH}"), String::from)
}
