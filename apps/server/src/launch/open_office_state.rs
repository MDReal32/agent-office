use std::path::Path;
use std::sync::PoisonError;

use super::launch_error::LaunchError;
use crate::app::build_office_state::build_office_state;
use crate::app::office_state::OfficeState;
use crate::app::office_state_sources::OfficeStateSources;
use crate::claude::claude_process_starter::claude_process_starter;
use crate::claude::find_claude_executable::find_claude_executable;
use crate::database::constants::DATABASE_FILE_NAME;
use crate::database::database_error::DatabaseError;
use crate::database::open_office_database::open_office_database;
use crate::github::github_service::GithubService;
use crate::programs::program_runner::ProgramRunner;
use crate::programs::run_program::run_program;
use crate::settings::environment::Environment;
use crate::settings::read_saved_settings::read_saved_settings;
use crate::settings::resolve_office_settings::resolve_office_settings;
use crate::workspace::load_office_config::load_office_config;

/// Reads what the routes share: the workspace's `office.yml`, its database, opened and migrated, and
/// the settings saved there with the environment's overrides, and the Claude Code it runs the
/// agents with.
pub fn open_office_state(workspace_root: &Path, environment: &Environment) -> Result<OfficeState, LaunchError> {
    let config = load_office_config(workspace_root)?;
    let database = open_office_database(&workspace_root.join(DATABASE_FILE_NAME))?;
    let saved = {
        let connection = database.lock().unwrap_or_else(PoisonError::into_inner);
        read_saved_settings(&connection).map_err(DatabaseError::from)?
    };
    let settings = resolve_office_settings(&saved, environment)?;

    let github = GithubService::new(&settings.github_host).map_err(LaunchError::GithubClient)?;
    let claude_executable = find_claude_executable(environment).map_err(LaunchError::Claude)?;

    Ok(build_office_state(OfficeStateSources {
        workspace_root: workspace_root.to_path_buf(),
        config,
        settings,
        database,
        github,
        environment: environment.clone(),
        claude: claude_process_starter(claude_executable),
        programs: ProgramRunner::new(|program, args, directory| Box::pin(run_program(program, args, directory))),
    })?)
}
