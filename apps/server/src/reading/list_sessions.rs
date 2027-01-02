use std::path::{Path, PathBuf};

use crate::claude::constants::SESSION_FILE_EXTENSION;

/// The transcripts right inside a Claude Code folder of sessions. A subagent's lie deeper and are left out.
pub fn list_sessions(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };

    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .is_some_and(|extension| extension == SESSION_FILE_EXTENSION)
        })
        .collect()
}
