use std::path::{Path, PathBuf};

use super::constants::RUN_DIRECTORY;

/// The folder of a workspace's running office, which holds its lock, process id, address and log. It ignores
/// itself in git, so the workspace's own `.gitignore` doesn't have to know it.
pub fn create_run_directory(workspace_root: &Path) -> std::io::Result<PathBuf> {
    let directory = workspace_root.join(RUN_DIRECTORY);
    std::fs::create_dir_all(&directory)?;
    let gitignore = directory.join(".gitignore");
    if !gitignore.exists() {
        std::fs::write(gitignore, "*\n")?;
    }

    Ok(directory)
}
