use std::path::Path;

/// The folder of a workspace's running office, which holds its lock, process id, address and log. It ignores
/// itself in git, so the workspace's own `.gitignore` doesn't have to know it.
pub fn create_run_directory(directory: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(directory)?;
    let gitignore = directory.join(".gitignore");
    if !gitignore.exists() {
        std::fs::write(gitignore, "*\n")?;
    }

    Ok(())
}
