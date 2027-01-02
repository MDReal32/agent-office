use std::path::{Path, PathBuf};

use super::constants::GIT_DIRECTORY;
use super::is_there::is_there;
use super::run_git::run_git;
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;

/// The worktrees of a repository beside its main checkout. One that isn't on this machine now, as on
/// a disk that isn't plugged in, is left out.
pub async fn list_worktrees(programs: &ProgramRunner, repository: &Path) -> Result<Vec<PathBuf>, ProgramError> {
    let listed = run_git(programs, &["worktree", "list", "--porcelain", "-z"], repository).await?;

    Ok(listed
        .split('\0')
        .filter_map(|field| field.strip_prefix("worktree "))
        .skip(1)
        .map(PathBuf::from)
        .filter(|worktree| is_there(&worktree.join(GIT_DIRECTORY)))
        .collect())
}
