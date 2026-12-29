use std::path::Path;

use super::add_home_repository::add_home_repository;
use super::clone_repository::clone_repository;
use super::connect_error::ConnectError;
use super::connection::Connection;
use crate::multirepo::constants::{GIT_DIRECTORY, GITMODULES_FILE};
use crate::multirepo::migration_journal::MigrationJournal;
use crate::multirepo::steps::add_submodule::add_submodule;
use crate::programs::program_runner::ProgramRunner;
use crate::workspace::constants::{HOME_CONFIG_FILE, REPOSITORIES_DIRECTORY};

/// Puts a repository into a home: its clone, its submodule when the home is a git repository, and its line
/// in `office.yml`. The `journal` knows how to take each of them back.
pub async fn add_repository(
    programs: &ProgramRunner,
    home: &Path,
    host: &str,
    connection: &Connection,
    journal: &mut MigrationJournal,
) -> Result<(), ConnectError> {
    let repositories = home.join(REPOSITORIES_DIRECTORY);
    if !repositories.exists() {
        journal.create_folder(&repositories)?;
    }
    journal.expect_tree(&repositories.join(&connection.name))?;
    let commit = clone_repository(programs, home, host, connection).await?;

    let config_file = home.join(HOME_CONFIG_FILE);
    journal.back_up(&config_file)?;
    add_home_repository(&config_file, &connection.name, &connection.github)?;

    let git = home.join(GIT_DIRECTORY);
    if !git.is_dir() {
        return Ok(());
    }
    for file in [git.join("config"), git.join("index"), home.join(GITMODULES_FILE)] {
        if file.exists() {
            journal.back_up(&file)?;
        } else {
            journal.expect_file(&file)?;
        }
    }
    add_submodule(programs, home, &connection.name, &connection.clone_address(), &commit).await?;

    Ok(())
}
