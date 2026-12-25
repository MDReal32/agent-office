use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::constants::WORK_DIRECTORY;
use crate::constants::OFFICE_HOME_DIRECTORY;

const NAME_BYTES: usize = 8;

/// Where the office of a workspace keeps its own copies of the projects: in the person's home, so
/// they never show up in the workspace, under a name that stays the same for the workspace.
pub fn find_work_directory(workspace_root: &Path, home: &Path) -> PathBuf {
    let workspace = workspace_root
        .canonicalize()
        .unwrap_or_else(|_| workspace_root.to_path_buf());
    let digest = Sha256::digest(workspace.to_string_lossy().as_bytes());

    home.join(OFFICE_HOME_DIRECTORY)
        .join(WORK_DIRECTORY)
        .join(hex::encode(&digest[..NAME_BYTES]))
}

#[cfg(test)]
mod tests {
    use super::find_work_directory;

    #[test]
    fn gives_each_workspace_a_folder_that_stays_the_same() {
        let home = tempfile::tempdir().unwrap();
        let (one, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());

        let folder = find_work_directory(one.path(), home.path());

        assert!(folder.starts_with(home.path().join(".agent-office/work")));
        assert_eq!(find_work_directory(one.path(), home.path()), folder);
        assert_ne!(find_work_directory(other.path(), home.path()), folder);
    }
}
