use std::path::{Path, PathBuf};

use crate::workspace::office_layout::OfficeLayout;

/// This office's executable. When it is installed in the repository that has just moved into the home,
/// the system may still name the place it was started from.
pub fn find_own_executable(layout: &OfficeLayout) -> std::io::Result<PathBuf> {
    let executable = std::env::current_exe()?;

    Ok(find_moved(&executable, layout).unwrap_or(executable))
}

fn find_moved(executable: &Path, layout: &OfficeLayout) -> Option<PathBuf> {
    if executable.exists() {
        return None;
    }
    let repository = layout.main_repository()?;
    let root = layout.root.canonicalize().ok()?;
    let inside = executable
        .strip_prefix(&layout.root)
        .or_else(|_| executable.strip_prefix(root))
        .ok()?;

    Some(repository.join(inside)).filter(|moved| moved.exists())
}

#[cfg(test)]
mod tests {
    use super::find_moved;
    use crate::workspace::office_layout::OfficeLayout;

    #[test]
    fn follows_an_executable_that_moved_with_its_repository() {
        let folder = tempfile::tempdir().unwrap();
        let layout = OfficeLayout::of_home(folder.path(), Some("repos/shop"));
        let before = folder.path().join("node_modules/agent-office");
        let after = folder.path().join("repos/shop/node_modules/agent-office");
        std::fs::create_dir_all(after.parent().unwrap()).unwrap();
        std::fs::write(&after, "").unwrap();

        assert_eq!(find_moved(&before, &layout), Some(after.clone()));
        assert_eq!(find_moved(&after, &layout), None);
        assert_eq!(find_moved(&folder.path().join("gone"), &layout), None);
    }
}
