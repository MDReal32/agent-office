use super::is_workspace_path::is_workspace_path;

/// Refuses a path that isn't inside the workspace, naming its field.
pub fn require_workspace_path(field: &str, value: &str) -> Result<(), String> {
    if !is_workspace_path(value) {
        return Err(format!(
            "{field}: must be a path inside the workspace, relative to its root"
        ));
    }

    Ok(())
}
