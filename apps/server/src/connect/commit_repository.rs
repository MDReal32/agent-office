use std::path::Path;

use super::connection::Connection;
use crate::multirepo::commit_in_home::commit_in_home;
use crate::multirepo::constants::{GIT_DIRECTORY, GITMODULES_FILE};
use crate::multirepo::run_git::run_git;
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;
use crate::workspace::constants::{HOME_CONFIG_FILE, REPOSITORIES_DIRECTORY};

/// Commits a repository that was put into a home, unless the owner has something of their own staged there,
/// which the commit would take along.
pub async fn commit_repository(
    programs: &ProgramRunner,
    home: &Path,
    connection: &Connection,
) -> Result<(), ProgramError> {
    if !home.join(GIT_DIRECTORY).is_dir() {
        return Ok(());
    }
    run_git(programs, &["add", "--", HOME_CONFIG_FILE], home).await?;
    let staged = run_git(programs, &["diff", "--cached", "--name-only"], home).await?;
    let repositories = format!("{REPOSITORIES_DIRECTORY}/");
    let is_the_offices =
        |path: &str| path == HOME_CONFIG_FILE || path == GITMODULES_FILE || path.starts_with(&repositories);
    if !staged.lines().all(is_the_offices) {
        tracing::info!("something else is staged in the office's folder, so the new repository isn't committed there");
        return Ok(());
    }

    commit_in_home(programs, home, &format!("chore: connect {}", connection.name)).await
}
