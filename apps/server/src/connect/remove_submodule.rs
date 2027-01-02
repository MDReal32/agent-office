use std::path::Path;

use super::remove_submodule_section::remove_submodule_section;
use crate::multirepo::constants::{GIT_DIRECTORY, GITMODULES_FILE};
use crate::multirepo::run_git::run_git;
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;
use crate::workspace::constants::REPOSITORIES_DIRECTORY;

/// Takes a repository out of what a home's git tracks: its entry in the index and its sections in
/// `.gitmodules` and `.git/config`. Its folder stays as it is, and one that never was a submodule changes
/// nothing.
pub async fn remove_submodule(programs: &ProgramRunner, home: &Path, name: &str) -> Result<(), ProgramError> {
    let path = format!("{REPOSITORIES_DIRECTORY}/{name}");
    let unstage = ["rm", "--cached", "--quiet", "--force", "--ignore-unmatch", "--", &path];
    run_git(programs, &unstage, home).await?;
    if home.join(GITMODULES_FILE).is_file() && remove_submodule_section(programs, home, GITMODULES_FILE, name).await? {
        run_git(programs, &["add", "--force", "--", GITMODULES_FILE], home).await?;
    }
    remove_submodule_section(programs, home, &format!("{GIT_DIRECTORY}/config"), name).await?;

    Ok(())
}
