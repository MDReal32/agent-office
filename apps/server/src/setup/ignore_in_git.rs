use std::path::Path;

use super::is_ignored_by_git::is_ignored_by_git;
use super::setup_error::SetupError;

const GIT_DIRECTORY: &str = ".git";

const GITIGNORE_FILE: &str = ".gitignore";

/// Adds `lines` to the workspace's `.gitignore`, after a blank line, when the workspace is a git
/// checkout that doesn't ignore `path` yet. Answers whether it added them.
pub async fn ignore_in_git(workspace_root: &Path, path: &str, lines: &[&str]) -> Result<bool, SetupError> {
    if !workspace_root.join(GIT_DIRECTORY).exists() || is_ignored_by_git(workspace_root, path).await? {
        return Ok(false);
    }

    let file = workspace_root.join(GITIGNORE_FILE);
    let mut text = std::fs::read_to_string(&file).unwrap_or_default();
    if !text.is_empty() {
        text.push_str(if text.ends_with('\n') { "\n" } else { "\n\n" });
    }
    text.push_str(&lines.join("\n"));
    text.push('\n');
    std::fs::write(&file, text).map_err(|error| SetupError::Write {
        file: file.clone(),
        problem: error.to_string(),
    })?;

    Ok(true)
}
