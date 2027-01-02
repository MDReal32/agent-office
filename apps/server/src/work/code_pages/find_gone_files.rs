use std::path::{Component, Path};

use crate::workspace::is_workspace_path::is_workspace_path;

/// The files and folders a page names that are inside the clone's folder but missing from it. A path of
/// more than one part counts only when the clone has its first folder, so that a branch such as
/// `agent-office/integration` or a package such as `@agent-office/api` isn't taken for a file that is gone.
pub fn find_gone_files(clone: &Path, named_files: &[String]) -> Vec<String> {
    named_files
        .iter()
        .filter(|path| is_workspace_path(path) && !clone.join(path).exists())
        .filter(|path| {
            let mut parts = Path::new(path)
                .components()
                .filter(|part| matches!(part, Component::Normal(_)));
            match (parts.next(), parts.next()) {
                (Some(first), Some(_)) => clone.join(first).exists(),
                _ => true,
            }
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::find_gone_files;

    #[test]
    fn names_the_files_that_are_missing_where_their_folder_is() {
        let clone = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(clone.path().join("src/list")).unwrap();
        std::fs::write(clone.path().join("src/list/keep.rs"), "").unwrap();
        let named: Vec<String> = [
            "src/list/keep.rs",
            "src/list",
            "src/list/old.rs",
            "src/drawer/",
            "Cargo.toml",
            "agent-office/integration",
            "../elsewhere/file.rs",
            "/etc/hosts",
        ]
        .map(str::to_owned)
        .to_vec();

        assert_eq!(
            find_gone_files(clone.path(), &named),
            ["src/list/old.rs", "src/drawer/", "Cargo.toml"]
        );
    }

    #[test]
    fn names_none_when_the_page_names_no_files() {
        let clone = tempfile::tempdir().unwrap();

        assert!(find_gone_files(clone.path(), &[]).is_empty());
    }
}
