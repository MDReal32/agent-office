use std::path::Path;

use crate::multirepo::constants::{GITMODULES_FILE, SUBMODULE_MODE};
use crate::multirepo::run_git::run_git;
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;
use crate::workspace::constants::REPOSITORIES_DIRECTORY;

/// Adds the repository that is already in the home's `repos/<name>` as a submodule whose changes the
/// home never shows, at `commit` and not at the one that is checked out. Git refuses to add one whose
/// changes are hidden already, so that is written afterwards.
pub async fn add_submodule(
    programs: &ProgramRunner,
    home: &Path,
    name: &str,
    url: &str,
    commit: &str,
) -> Result<(), ProgramError> {
    let path = format!("{REPOSITORIES_DIRECTORY}/{name}");
    run_git(
        programs,
        &[
            "submodule",
            "--quiet",
            "add",
            "--force",
            "--name",
            name,
            "--",
            url,
            &path,
        ],
        home,
    )
    .await?;
    let setting = format!("submodule.{name}.ignore");
    run_git(programs, &["config", "--file", GITMODULES_FILE, &setting, "all"], home).await?;
    run_git(programs, &["add", "--force", "--", GITMODULES_FILE], home).await?;
    let entry = format!("{SUBMODULE_MODE},{commit},{path}");
    run_git(programs, &["update-index", "--cacheinfo", &entry], home).await?;

    Ok(())
}
