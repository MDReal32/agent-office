use std::path::Path;

/// Whether `path` names anything, a link that leads nowhere included.
pub fn is_there(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}
