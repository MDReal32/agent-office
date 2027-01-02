use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use super::find_network_urls::find_network_urls;
use super::find_work_directory::find_work_directory;
use super::launch_error::LaunchError;
use super::launch_options::LaunchOptions;
use crate::app::build_office_state::build_office_state;
use crate::app::office_state::OfficeState;
use crate::app::office_state_sources::OfficeStateSources;
use crate::claude::claude_process_starter::claude_process_starter;
use crate::database::database_error::DatabaseError;
use crate::database::open_office_database::open_office_database;
use crate::github::github_service::GithubService;
use crate::programs::program_runner::ProgramRunner;
use crate::programs::run_program::run_program;
use crate::settings::environment::Environment;
use crate::settings::read_saved_settings::read_saved_settings;
use crate::settings::read_time_zone::read_time_zone;
use crate::settings::resolve_office_settings::resolve_office_settings;
use crate::work::clock::Clock;
use crate::workspace::load_office_config::load_office_config;
use crate::workspace::office_layout::OfficeLayout;

/// Reads what the routes share: the workspace's `office.yml`, its database, opened and migrated, and
/// the settings saved there with the environment's overrides, with the Claude Code it runs the
/// agents with.
pub fn open_office_state(
    layout: &OfficeLayout,
    environment: &Environment,
    claude_executable: PathBuf,
    home: &Path,
    options: LaunchOptions,
) -> Result<OfficeState, LaunchError> {
    let config = load_office_config(&layout.config_file)?;
    let database = open_office_database(&layout.database_file)?;
    let saved = {
        let connection = database.lock().unwrap_or_else(PoisonError::into_inner);
        read_saved_settings(&connection).map_err(DatabaseError::from)?
    };
    let mut settings = resolve_office_settings(&saved, environment)?;
    settings.network_urls = find_network_urls(&settings.office_url, options)?;

    let github = GithubService::new(&settings.github_host).map_err(LaunchError::GithubClient)?;

    Ok(build_office_state(OfficeStateSources {
        layout: layout.clone(),
        config,
        settings,
        database,
        github,
        environment: environment.clone(),
        time_zone: read_time_zone(),
        claude: claude_process_starter(claude_executable),
        programs: ProgramRunner::new(|program, args, directory| Box::pin(run_program(program, args, directory))),
        work_directory: find_work_directory(&layout.root, home),
        clock: Clock::default(),
    })?)
}
