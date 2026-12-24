use std::path::Path;

use super::parse_checkout_status::parse_checkout_status;
use crate::programs::constants::GIT;
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;

/// Why the workspace's checkout isn't free now, one sentence each, or nothing when it is.
pub async fn read_checkout_state(programs: &ProgramRunner, workspace_root: &Path) -> Result<Vec<String>, ProgramError> {
    let status = programs
        .run(GIT, &["status", "--porcelain=v1", "--branch"], workspace_root)
        .await?;

    Ok(parse_checkout_status(&status))
}
