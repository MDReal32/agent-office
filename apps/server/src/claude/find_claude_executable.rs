use std::path::PathBuf;

use super::claude_error::ClaudeError;
use super::constants::CLAUDE_EXECUTABLE;
use crate::settings::environment::Environment;

// TODO: run the Claude Code executable setup downloads, in step 14 group 5 of the migration plan.
/// The Claude Code executable on the `PATH` the office was started with.
pub fn find_claude_executable(environment: &Environment) -> Result<PathBuf, ClaudeError> {
    let path = environment.get("PATH").ok_or(ClaudeError::NotFound)?;
    let names = [CLAUDE_EXECUTABLE.to_owned(), format!("{CLAUDE_EXECUTABLE}.exe")];

    std::env::split_paths(path)
        .flat_map(|directory| names.iter().map(move |name| directory.join(name)))
        .find(|candidate| candidate.is_file())
        .ok_or(ClaudeError::NotFound)
}
