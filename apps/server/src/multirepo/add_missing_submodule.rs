use super::commit_in_home::commit_in_home;
use super::constants::{GIT_DIRECTORY, SUBMODULE_COMMIT_MESSAGE};
use super::find_submodule_source::find_submodule_source;
use super::multirepo_error::MultirepoError;
use super::run_git::run_git;
use super::steps::add_submodule::add_submodule;
use super::submodule_source::SubmoduleSource;
use crate::programs::program_runner::ProgramRunner;
use crate::workspace::office_layout::OfficeLayout;

/// Adds the home's project as a submodule once a commit of it is on its remote, when none was as it
/// moved in. It waits while the owner has something else staged in the home. Answers whether it added
/// it.
pub async fn add_missing_submodule(layout: &OfficeLayout, programs: &ProgramRunner) -> Result<bool, MultirepoError> {
    let home = &layout.root;
    let Some(repository) = layout.main_repository() else {
        return Ok(false);
    };
    let Some(path) = repository.strip_prefix(home).ok().and_then(|path| path.to_str()) else {
        return Ok(false);
    };
    let Some(name) = repository.file_name().and_then(|name| name.to_str()) else {
        return Ok(false);
    };
    if !home.join(GIT_DIRECTORY).exists() || !repository.join(GIT_DIRECTORY).exists() {
        return Ok(false);
    }
    if !run_git(programs, &["ls-files", "--", path], home).await?.is_empty() {
        return Ok(false);
    }
    let SubmoduleSource::Ready { url, commit } = find_submodule_source(programs, repository).await? else {
        return Ok(false);
    };
    let is_staged = !run_git(programs, &["diff", "--cached", "--name-only"], home)
        .await?
        .is_empty();
    if is_staged {
        return Ok(false);
    }

    add_submodule(programs, home, name, &url, &commit).await?;
    commit_in_home(programs, home, SUBMODULE_COMMIT_MESSAGE).await?;

    Ok(true)
}
