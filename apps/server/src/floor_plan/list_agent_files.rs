use std::path::{Path, PathBuf};

use super::constants::AGENT_FILE_EXTENSION;

/// The markdown files in an agents folder, in the order of their names, or none when the folder
/// isn't there.
pub fn list_agent_files(agents_directory: &Path) -> std::io::Result<Vec<PathBuf>> {
    if !agents_directory.exists() {
        return Ok(Vec::new());
    }
    let mut agent_files = Vec::new();
    for entry in std::fs::read_dir(agents_directory)? {
        let entry = entry?;
        let path = entry.path();
        let is_agent_file = path
            .extension()
            .is_some_and(|extension| extension == AGENT_FILE_EXTENSION);
        if is_agent_file && entry.file_type()?.is_file() {
            agent_files.push(path);
        }
    }
    agent_files.sort();

    Ok(agent_files)
}
