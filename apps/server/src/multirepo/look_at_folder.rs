use std::ffi::OsString;
use std::path::Path;

use super::constants::UNCOUNTED_ENTRIES;
use super::folder_kind::FolderKind;
use crate::setup::read_git_root::read_git_root;
use crate::workspace::find_office_layout::find_office_layout;
use crate::workspace::workspace_error::WorkspaceError;

/// Tells what `directory` is: part of an office home, an empty folder, or part of a repository.
pub async fn look_at_folder(directory: &Path) -> Result<FolderKind, WorkspaceError> {
    match find_office_layout(directory) {
        Ok(layout) if layout.is_home() => return Ok(FolderKind::Home(layout)),
        Ok(_) | Err(WorkspaceError::NotFound(_)) => {}
        Err(error) => return Err(error),
    }
    let is_uncounted = |name: OsString| UNCOUNTED_ENTRIES.iter().any(|&uncounted| name == uncounted);
    let is_empty = std::fs::read_dir(directory)
        .is_ok_and(|mut entries| entries.all(|entry| entry.is_ok_and(|entry| is_uncounted(entry.file_name()))));
    if is_empty {
        return Ok(FolderKind::Empty(directory.to_path_buf()));
    }

    Ok(match read_git_root(directory).await {
        Some(root) => FolderKind::Repository(root.canonicalize().unwrap_or(root)),
        None => FolderKind::Other(directory.to_path_buf()),
    })
}
