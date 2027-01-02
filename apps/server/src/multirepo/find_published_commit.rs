use std::path::Path;

use super::run_git::run_git;
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;

/// The checked-out commit, or the last one before it that `remote` has as far as this repository
/// knows. A commit that is only here would break every clone of the home.
pub async fn find_published_commit(
    programs: &ProgramRunner,
    repository: &Path,
    remote: &str,
) -> Result<Option<String>, ProgramError> {
    let published = format!("--remotes={remote}");
    let unpublished = run_git(
        programs,
        &["rev-list", "--boundary", "HEAD", "--not", &published],
        repository,
    )
    .await?;
    if unpublished.is_empty() {
        return Ok(Some(run_git(programs, &["rev-parse", "HEAD"], repository).await?));
    }

    Ok(unpublished
        .lines()
        .find_map(|line| line.strip_prefix('-'))
        .map(str::to_owned))
}
