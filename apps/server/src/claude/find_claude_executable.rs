use std::path::{Path, PathBuf};

use super::constants::{CLAUDE_CODE_DIRECTORY, CLAUDE_CODE_VERSION, CLAUDE_EXECUTABLE};
use crate::constants::OFFICE_HOME_DIRECTORY;

/// Where the office keeps the Claude Code it runs its agents with, once for every workspace on the
/// machine. It is always the version the office is made for, whatever `claude` the person runs.
pub fn find_claude_executable(home: &Path) -> PathBuf {
    home.join(OFFICE_HOME_DIRECTORY)
        .join(CLAUDE_CODE_DIRECTORY)
        .join(CLAUDE_CODE_VERSION)
        .join(format!("{CLAUDE_EXECUTABLE}{}", std::env::consts::EXE_SUFFIX))
}
