use std::path::Path;

use crate::multirepo::commit_in_home::commit_in_home;
use crate::multirepo::constants::{GIT_DIRECTORY, GITIGNORE_FILE, GITMODULES_FILE, HOME_COMMIT_MESSAGE};
use crate::multirepo::migration_journal::MigrationJournal;
use crate::multirepo::multirepo_error::MultirepoError;
use crate::multirepo::run_git::run_git;
use crate::multirepo::steps::add_submodule::add_submodule;
use crate::programs::program_runner::ProgramRunner;
use crate::workspace::constants::{HOME_CONFIG_FILE, REPOSITORIES_DIRECTORY};

/// Makes the home a git repository with its own files in the first commit, and with the project as a
/// submodule when it is given with the address it is cloned from.
pub async fn start_home_repository(
    home: &Path,
    submodule: Option<(&str, &str)>,
    programs: &ProgramRunner,
    journal: &mut MigrationJournal,
) -> Result<(), MultirepoError> {
    journal.expect_tree(&home.join(GIT_DIRECTORY))?;
    run_git(programs, &["init", "--quiet"], home).await?;
    let mut paths = vec![GITIGNORE_FILE.to_owned(), HOME_CONFIG_FILE.to_owned()];
    if let Some((name, url)) = submodule {
        journal.expect_file(&home.join(GITMODULES_FILE))?;
        add_submodule(programs, home, name, url).await?;
        paths.extend([GITMODULES_FILE.to_owned(), format!("{REPOSITORIES_DIRECTORY}/{name}")]);
    }
    run_git(
        programs,
        &["add", "--force", "--", GITIGNORE_FILE, HOME_CONFIG_FILE],
        home,
    )
    .await?;
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    commit_in_home(programs, home, HOME_COMMIT_MESSAGE, &paths).await?;

    Ok(())
}
