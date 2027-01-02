use std::io::ErrorKind;
use std::path::Path;

/// Whether the office a file in the person's home tells about, whose last line is its workspace, runs in
/// `workspace_root`.
pub fn is_office_of_workspace(hook_target: &Path, workspace_root: &Path) -> std::io::Result<bool> {
    let written = match std::fs::read_to_string(hook_target) {
        Ok(written) => written,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    let workspace = workspace_root.canonicalize()?;

    Ok(written.lines().last() == Some(&*workspace.to_string_lossy()))
}
