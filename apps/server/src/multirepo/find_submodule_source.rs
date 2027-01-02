use std::path::Path;

use super::find_published_commit::find_published_commit;
use super::find_remote::find_remote;
use super::is_relative_address::is_relative_address;
use super::run_git::run_git;
use super::submodule_source::SubmoduleSource;
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;

/// Looks up what the home can write down of a project so that everyone who clones the home gets it.
pub async fn find_submodule_source(
    programs: &ProgramRunner,
    repository: &Path,
) -> Result<SubmoduleSource, ProgramError> {
    let Some(remote) = find_remote(programs, repository).await? else {
        return Ok(SubmoduleSource::NoRemote);
    };
    if is_relative_address(&remote.url) {
        return Ok(SubmoduleSource::RelativeRemote);
    }
    let status = run_git(
        programs,
        &[
            "--no-optional-locks",
            "status",
            "--porcelain=v2",
            "--branch",
            "--untracked-files=no",
        ],
        repository,
    )
    .await?;
    if status.lines().any(|line| line == "# branch.oid (initial)") {
        return Ok(SubmoduleSource::NoCommit);
    }
    let commit = find_published_commit(programs, repository, &remote.name).await?;

    Ok(
        commit.map_or(SubmoduleSource::NothingPushed, |commit| SubmoduleSource::Ready {
            url: remote.url,
            commit,
        }),
    )
}
