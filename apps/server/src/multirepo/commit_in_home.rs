use std::path::Path;

use super::run_git::run_git;
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;
use crate::work::repository::constants::FALLBACK_AUTHOR;

/// Commits what is staged in an office home, as the person git knows there, or as the office when it
/// knows none. Naming the paths instead would write down the submodule's checked-out commit.
pub async fn commit_in_home(programs: &ProgramRunner, home: &Path, message: &str) -> Result<(), ProgramError> {
    let mut args = Vec::new();
    let mut author = Vec::new();
    for (setting, fallback) in [("user.name", FALLBACK_AUTHOR.0), ("user.email", FALLBACK_AUTHOR.1)] {
        if run_git(programs, &["config", "--get", setting], home).await.is_err() {
            author.push(format!("{setting}={fallback}"));
        }
    }
    for setting in &author {
        args.extend(["-c", setting]);
    }
    args.extend(["commit", "--quiet", "--message", message]);
    run_git(programs, &args, home).await?;

    Ok(())
}
