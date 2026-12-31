use std::path::Path;

use crate::multirepo::run_git::run_git;
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;

/// Takes a submodule's section out of one of a home's git files, and says whether the file had one. Git
/// fails on a section that isn't there, so the file is asked first.
pub async fn remove_submodule_section(
    programs: &ProgramRunner,
    home: &Path,
    file: &str,
    name: &str,
) -> Result<bool, ProgramError> {
    let section = format!("submodule.{name}");
    let keys = run_git(programs, &["config", "--file", file, "--name-only", "--list"], home).await?;
    let is_in_section = |key: &str| {
        key.strip_prefix(&section)
            .and_then(|rest| rest.strip_prefix('.'))
            .is_some_and(|variable| !variable.contains('.'))
    };
    if !keys.lines().any(is_in_section) {
        return Ok(false);
    }
    let remove = ["config", "--file", file, "--remove-section", &section];
    run_git(programs, &remove, home).await?;

    Ok(true)
}
