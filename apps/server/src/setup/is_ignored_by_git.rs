use std::path::Path;
use std::process::Stdio;

use tokio::process::Command;

use crate::programs::constants::GIT;
use crate::programs::program_error::ProgramError;

const IGNORED_EXIT_CODE: i32 = 0;

const NOT_IGNORED_EXIT_CODE: i32 = 1;

pub async fn is_ignored_by_git(checkout: &Path, path: &str) -> Result<bool, ProgramError> {
    let command = || format!("git check-ignore --quiet {path}");
    let output = Command::new(GIT)
        .args(["check-ignore", "--quiet", path])
        .current_dir(checkout)
        .stdin(Stdio::null())
        .output()
        .await
        .map_err(|source| ProgramError::Start {
            command: command(),
            source,
        })?;

    match output.status.code() {
        Some(IGNORED_EXIT_CODE) => Ok(true),
        Some(NOT_IGNORED_EXIT_CODE) => Ok(false),
        _ => Err(ProgramError::Failed {
            command: command(),
            output: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        }),
    }
}
