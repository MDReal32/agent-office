use std::path::{Path, PathBuf};

use crate::multirepo::constants::GIT_DIRECTORY;
use crate::multirepo::migration_journal::MigrationJournal;
use crate::multirepo::multirepo_error::MultirepoError;
use crate::multirepo::run_git::run_git;
use crate::programs::program_runner::ProgramRunner;

/// Has git join the moved repository and its worktrees again, which know each other by their paths.
pub async fn repair_worktrees(
    repository: &Path,
    worktrees: &[PathBuf],
    programs: &ProgramRunner,
    journal: &mut MigrationJournal,
) -> Result<(), MultirepoError> {
    if worktrees.is_empty() {
        return Ok(());
    }
    let git_directory = repository.join(GIT_DIRECTORY);
    journal.back_up(&git_directory.join("config"))?;
    for known in std::fs::read_dir(git_directory.join("worktrees"))? {
        let link = known?.path().join("gitdir");
        if link.is_file() {
            journal.back_up(&link)?;
        }
    }
    for worktree in worktrees {
        journal.back_up(&worktree.join(GIT_DIRECTORY))?;
    }

    let paths: Vec<_> = worktrees.iter().map(|worktree| worktree.to_string_lossy()).collect();
    let args: Vec<&str> = ["worktree", "repair"]
        .into_iter()
        .chain(paths.iter().map(AsRef::as_ref))
        .collect();
    run_git(programs, &args, repository).await?;

    Ok(())
}
