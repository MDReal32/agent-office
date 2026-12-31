use std::path::Path;

use crate::multirepo::commit_in_home::commit_in_home;
use crate::multirepo::constants::{
    GIT_DIRECTORY, GITIGNORE_FILE, GITMODULES_FILE, HOME_COMMIT_MESSAGE, HOME_PROJECTS_RULE_FILE,
};
use crate::multirepo::migration_journal::MigrationJournal;
use crate::multirepo::multirepo_error::MultirepoError;
use crate::multirepo::run_git::run_git;
use crate::multirepo::steps::add_submodule::add_submodule;
use crate::programs::program_runner::ProgramRunner;
use crate::workspace::constants::HOME_CONFIG_FILE;

/// Makes the home a git repository with its own files in the first commit, and with the project as a
/// submodule when it is given with the address it is cloned from and the commit to write down.
pub async fn start_home_repository(
    home: &Path,
    submodule: Option<(&str, &str, &str)>,
    programs: &ProgramRunner,
    journal: &mut MigrationJournal,
) -> Result<(), MultirepoError> {
    journal.expect_tree(&home.join(GIT_DIRECTORY))?;
    run_git(programs, &["init", "--quiet"], home).await?;
    if let Some((name, url, commit)) = submodule {
        journal.expect_file(&home.join(GITMODULES_FILE))?;
        add_submodule(programs, home, name, url, commit).await?;
    }
    run_git(
        programs,
        &[
            "add",
            "--force",
            "--",
            GITIGNORE_FILE,
            HOME_PROJECTS_RULE_FILE,
            HOME_CONFIG_FILE,
        ],
        home,
    )
    .await?;
    commit_in_home(programs, home, HOME_COMMIT_MESSAGE).await?;

    Ok(())
}
