use super::commit_in_home::commit_in_home;
use super::constants::{GIT_DIRECTORY, GITMODULES_FILE, SUBMODULE_COMMIT_MESSAGE};
use super::find_remote_url::find_remote_url;
use super::is_relative_address::is_relative_address;
use super::multirepo_error::MultirepoError;
use super::run_git::run_git;
use super::steps::add_submodule::add_submodule;
use crate::programs::program_runner::ProgramRunner;
use crate::workspace::office_layout::OfficeLayout;

/// Adds the home's project as a submodule once it has a remote and a commit, when it had none as it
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
    let Some(url) = find_remote_url(programs, repository).await? else {
        return Ok(false);
    };
    let has_commit = !run_git(programs, &["for-each-ref", "--count=1"], repository)
        .await?
        .is_empty();
    let is_staged = !run_git(programs, &["diff", "--cached", "--name-only"], home)
        .await?
        .is_empty();
    if !has_commit || is_staged || is_relative_address(&url) {
        return Ok(false);
    }

    add_submodule(programs, home, name, &url).await?;
    commit_in_home(programs, home, SUBMODULE_COMMIT_MESSAGE, &[GITMODULES_FILE, path]).await?;

    Ok(true)
}
