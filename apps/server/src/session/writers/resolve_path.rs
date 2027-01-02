use std::path::{Component, Path, PathBuf};

/// `path` from `directory` with its `.` and `..` followed, without looking at the disk.
pub fn resolve_path(directory: &Path, path: &str) -> PathBuf {
    let mut resolved = PathBuf::new();
    for component in directory.join(path).components() {
        match component {
            Component::ParentDir => {
                resolved.pop();
            }
            Component::CurDir => {}
            other => resolved.push(other),
        }
    }

    resolved
}
