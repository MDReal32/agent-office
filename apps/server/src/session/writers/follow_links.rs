use std::path::{Path, PathBuf};

/// The path with the links of its deepest part that is on the disk followed, since a file about to be
/// written is not there yet.
pub fn follow_links(path: &Path) -> PathBuf {
    path.ancestors()
        .find_map(|existing| {
            let real = existing.canonicalize().ok()?;
            let rest = path.strip_prefix(existing).ok()?;
            Some(if rest.as_os_str().is_empty() {
                real
            } else {
                real.join(rest)
            })
        })
        .unwrap_or_else(|| path.to_path_buf())
}
