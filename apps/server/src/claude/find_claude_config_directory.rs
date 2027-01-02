use std::path::{Path, PathBuf};

use super::constants::{CLAUDE_CONFIG_DIR_VARIABLE, CLAUDE_CONFIG_DIRECTORY};
use crate::settings::environment::Environment;

/// Claude Code's configuration folder for the environment the agents run with.
pub fn find_claude_config_directory(environment: &Environment) -> Option<PathBuf> {
    if let Some(directory) = environment.get(CLAUDE_CONFIG_DIR_VARIABLE) {
        return Some(PathBuf::from(directory));
    }

    environment
        .get("HOME")
        .or_else(|| environment.get("USERPROFILE"))
        .map(|home| Path::new(home).join(CLAUDE_CONFIG_DIRECTORY))
}
