use std::path::Path;

use super::disconnect_error::DisconnectError;
use crate::multirepo::constants::GIT_DIRECTORY;
use crate::multirepo::migration_journal::MigrationJournal;
use crate::multirepo::run_git::run_git;
use crate::programs::program_runner::ProgramRunner;

const WORK_FOLDER: &str = "core.worktree";

/// Gives a repository that left a home the git folder the home kept for it, in place of the file that
/// pointed there, so that it is a whole repository on its own. Git runs in the home: in the kept folder it
/// would still look for the repository where it was.
pub async fn move_git_folder(
    programs: &ProgramRunner,
    home: &Path,
    module: &Path,
    kept: &Path,
    journal: &mut MigrationJournal,
) -> Result<(), DisconnectError> {
    let git = kept.join(GIT_DIRECTORY);
    journal.set_aside(&git)?;
    journal.move_entry(module, &git)?;

    let config = git.join("config");
    journal.back_up(&config)?;
    let config = config.to_string_lossy();
    let keys = run_git(programs, &["config", "--file", &config, "--name-only", "--list"], home).await?;
    if keys.lines().any(|key| key == WORK_FOLDER) {
        let forget = ["config", "--file", &config, "--unset-all", WORK_FOLDER];
        run_git(programs, &forget, home).await?;
    }

    Ok(())
}
