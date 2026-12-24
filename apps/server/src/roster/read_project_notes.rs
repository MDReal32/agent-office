use std::io::ErrorKind;
use std::path::Path;

use super::constants::{PROJECT_NOTES_FILE, PROJECT_NOTES_MAX_LENGTH};

/// The start of the workspace's `CLAUDE.md`, or None when it has none.
pub fn read_project_notes(workspace_root: &Path) -> std::io::Result<Option<String>> {
    match std::fs::read(workspace_root.join(PROJECT_NOTES_FILE)) {
        Ok(notes) => Ok(Some(
            String::from_utf8_lossy(&notes)
                .chars()
                .take(PROJECT_NOTES_MAX_LENGTH)
                .collect(),
        )),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
