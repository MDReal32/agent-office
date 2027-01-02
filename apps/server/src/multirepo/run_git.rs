use std::path::Path;

use crate::programs::constants::GIT;
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;
use crate::work::repository::constants::SAFE_GIT_OPTIONS;

/// Runs git for a migration, without the hooks and helpers of the repository it looks at.
pub async fn run_git(programs: &ProgramRunner, args: &[&str], directory: &Path) -> Result<String, ProgramError> {
    let args: Vec<&str> = SAFE_GIT_OPTIONS.iter().chain(args).copied().collect();

    programs.run(GIT, &args, directory).await
}
