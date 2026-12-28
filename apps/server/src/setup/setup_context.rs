use std::path::PathBuf;

use super::office_source::OfficeSource;
use crate::github::github_endpoints::GithubEndpoints;
use crate::settings::environment::Environment;

/// What setup starts from. `find_github` tells where a GitHub host takes the check of the App's client
/// ID and secret, and `discord_api` where Discord answers, so a test can stand in for both.
/// `open_page` opens an address in the person's browser.
pub struct SetupContext {
    pub start_directory: PathBuf,
    pub office_source: OfficeSource,
    pub environment: Environment,
    pub time_zone: Option<String>,
    pub find_github: Box<dyn Fn(&str) -> GithubEndpoints>,
    pub discord_api: String,
    pub open_page: Box<dyn Fn(&str)>,
}
