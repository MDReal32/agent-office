use std::path::PathBuf;

use crate::claude::claude_starter::ClaudeStarter;
use crate::database::office_database::OfficeDatabase;
use crate::github::github_service::GithubService;
use crate::programs::program_runner::ProgramRunner;
use crate::settings::environment::Environment;
use crate::settings::office_settings::OfficeSettings;
use crate::work::clock::Clock;
use crate::workspace::office_config::OfficeConfig;
use crate::workspace::office_layout::OfficeLayout;

/// What the office's state is built from: what it read at start, the environment it was started
/// in, the computer's time zone, the GitHub it signs people in with, and how it starts Claude Code and runs git and `gh`.
#[derive(Debug)]
pub struct OfficeStateSources {
    pub layout: OfficeLayout,
    pub config: OfficeConfig,
    pub settings: OfficeSettings,
    pub database: OfficeDatabase,
    pub github: GithubService,
    pub environment: Environment,
    pub time_zone: Option<String>,
    pub claude: ClaudeStarter,
    pub programs: ProgramRunner,
    /// Where the office keeps its own copies of the projects it works on by itself.
    pub work_directory: PathBuf,
    pub clock: Clock,
}
