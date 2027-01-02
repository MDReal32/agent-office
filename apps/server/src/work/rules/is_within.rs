use std::path::Path;

/// Whether `path` lies in `root` itself, there or not yet, and not behind a link to another place.
pub fn is_within(root: &Path, path: &str) -> bool {
    let Ok(real_root) = root.canonicalize() else {
        return false;
    };

    Path::new(path)
        .ancestors()
        .find(|part| root.join(part).symlink_metadata().is_ok())
        .is_some_and(|part| {
            root.join(part)
                .canonicalize()
                .is_ok_and(|real| real == real_root.join(part))
        })
}

#[cfg(all(test, unix))]
mod tests {
    use super::is_within;

    #[test]
    fn follows_no_link_to_another_place() {
        let root = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join(".claude/rules")).unwrap();
        std::os::unix::fs::symlink(elsewhere.path(), root.path().join(".claude/rules/shared")).unwrap();

        assert!(is_within(root.path(), ".claude/rules/git.md"));
        assert!(is_within(root.path(), ".claude/rules/new/git.md"));
        assert!(!is_within(root.path(), ".claude/rules/shared/git.md"));
    }
}
