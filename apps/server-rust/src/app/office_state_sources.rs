use std::path::PathBuf;

use crate::database::office_database::OfficeDatabase;
use crate::github::github_service::GithubService;
use crate::settings::office_settings::OfficeSettings;
use crate::workspace::office_config::OfficeConfig;

/// What the office's state is built from: what it read at start, and the GitHub it signs people in
/// with.
#[derive(Debug)]
pub struct OfficeStateSources {
    pub workspace_root: PathBuf,
    pub config: OfficeConfig,
    pub settings: OfficeSettings,
    pub database: OfficeDatabase,
    pub github: GithubService,
}
