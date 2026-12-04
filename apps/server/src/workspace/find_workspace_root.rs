use std::path::{Path, PathBuf};

use super::constants::OFFICE_CONFIG_FILE;
use super::workspace_error::WorkspaceError;

/// The office runs inside its workspace: the nearest folder at or above `start_directory` that holds
/// `.claude/office/office.yml`, the way git finds a repository from any folder inside it.
pub fn find_workspace_root(start_directory: &Path) -> Result<PathBuf, WorkspaceError> {
    let start = std::path::absolute(start_directory).unwrap_or_else(|_| start_directory.to_path_buf());

    start
        .ancestors()
        .find(|directory| directory.join(OFFICE_CONFIG_FILE).is_file())
        .map(Path::to_path_buf)
        .ok_or_else(|| WorkspaceError::NotFound(start_directory.to_path_buf()))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::find_workspace_root;
    use crate::workspace::constants::OFFICE_CONFIG_FILE;
    use crate::workspace::workspace_error::WorkspaceError;

    fn create_workspace() -> tempfile::TempDir {
        let workspace = tempfile::tempdir().unwrap();
        let config = workspace.path().join(OFFICE_CONFIG_FILE);
        fs::create_dir_all(config.parent().unwrap()).unwrap();
        fs::write(config, "coordinator:\n  agent: coordinator\n").unwrap();
        workspace
    }

    #[test]
    fn finds_the_workspace_from_its_root() {
        let workspace = create_workspace();

        assert_eq!(find_workspace_root(workspace.path()).unwrap(), workspace.path());
    }

    #[test]
    fn finds_the_workspace_from_a_folder_inside_it() {
        let workspace = create_workspace();
        let nested = workspace.path().join("apps/client/src");
        fs::create_dir_all(&nested).unwrap();

        assert_eq!(find_workspace_root(&nested).unwrap(), workspace.path());
    }

    #[test]
    fn refuses_a_folder_outside_any_workspace() {
        let folder = tempfile::tempdir().unwrap();

        let error = find_workspace_root(folder.path()).unwrap_err();

        assert!(matches!(error, WorkspaceError::NotFound(_)));
        assert!(error.to_string().contains("run `agent-office setup`"));
    }
}
