use std::path::{Path, PathBuf};

use super::constants::MIGRATION_DIRECTORY;
use super::find_workspace_root::find_workspace_root;
use super::is_office_home::is_office_home;
use super::office_layout::OfficeLayout;
use super::read_home_layout::read_home_layout;
use super::workspace_error::WorkspaceError;

/// The office `start_directory` belongs to: the nearest office home at or above it, else the nearest
/// workspace. A home's repository may still hold the `office.yml` it had in single mode, so the home
/// goes first.
pub fn find_office_layout(start_directory: &Path) -> Result<OfficeLayout, WorkspaceError> {
    let start = std::path::absolute(start_directory).unwrap_or_else(|_| start_directory.to_path_buf());
    if let Some(directory) = find_above(&start, |directory| directory.join(MIGRATION_DIRECTORY).is_dir()) {
        return Err(WorkspaceError::Migrating(directory));
    }
    if let Some(home) = find_above(&start, is_office_home) {
        return read_home_layout(&home);
    }

    find_workspace_root(start_directory).map(|root| OfficeLayout::of_workspace(&root))
}

fn find_above(start: &Path, is_it: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    start
        .ancestors()
        .find(|directory| is_it(directory))
        .map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::find_office_layout;
    use crate::workspace::constants::{HOME_CONFIG_FILE, MIGRATION_DIRECTORY, OFFICE_CONFIG_FILE};
    use crate::workspace::office_layout::OfficeLayout;
    use crate::workspace::workspace_error::WorkspaceError;

    const CONFIG: &str = "coordinator:\n  agent: coordinator\n";

    fn write(file: &Path, text: &str) {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    #[test]
    fn keeps_a_workspaces_files_where_single_mode_has_them() {
        let workspace = tempfile::tempdir().unwrap();
        let root = workspace.path();
        write(&root.join(OFFICE_CONFIG_FILE), CONFIG);

        let layout = find_office_layout(root).unwrap();

        assert!(!layout.is_home());
        assert_eq!(layout.root, root);
        assert_eq!(layout.workspace_root, root);
        assert_eq!(layout.config_file, root.join(".claude/office/office.yml"));
        assert_eq!(layout.database_file, root.join("agent-office.db"));
        assert_eq!(layout.run_directory, root.join(".claude/office/run"));
    }

    #[test]
    fn finds_the_home_from_its_repository_that_still_has_a_config_of_its_own() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path();
        write(
            &root.join(HOME_CONFIG_FILE),
            &format!("multirepo:\n  main: repos/shop\n{CONFIG}"),
        );
        write(&root.join("repos/shop").join(OFFICE_CONFIG_FILE), CONFIG);
        fs::create_dir_all(root.join("repos/shop/src")).unwrap();

        for directory in [root.to_path_buf(), root.join("repos/shop/src")] {
            let layout = find_office_layout(&directory).unwrap();

            assert_eq!(layout, OfficeLayout::of_home(root, Some("repos/shop")));
            assert_eq!(layout.main_repository(), Some(root.join("repos/shop").as_path()));
            assert_eq!(layout.database_file, root.join(".state/agent-office.db"));
        }
    }

    #[test]
    fn works_in_the_home_itself_while_it_has_no_repository() {
        for marker in ["multirepo: {}\n", "multirepo:\n"] {
            let home = tempfile::tempdir().unwrap();
            write(&home.path().join(HOME_CONFIG_FILE), &format!("{marker}{CONFIG}"));

            let layout = find_office_layout(home.path()).unwrap();

            assert!(layout.is_home());
            assert_eq!(layout.workspace_root, home.path());
            assert_eq!(layout.main_repository(), None);
        }
    }

    #[test]
    fn names_a_main_repository_that_is_not_there() {
        let home = tempfile::tempdir().unwrap();
        write(
            &home.path().join(HOME_CONFIG_FILE),
            &format!("multirepo:\n  main: repos/gone\n{CONFIG}"),
        );

        let error = find_office_layout(home.path()).unwrap_err().to_string();

        assert!(error.contains("multirepo.main"), "{error}");
    }

    #[test]
    fn refuses_two_projects_of_a_home_in_one_repository() {
        let home = tempfile::tempdir().unwrap();
        fs::create_dir_all(home.path().join("repos/shop")).unwrap();
        write(
            &home.path().join(HOME_CONFIG_FILE),
            &format!("multirepo:\n  main: repos/shop\n{CONFIG}work:\n  projects:\n    shop: {{}}\n    blog: {{}}\n"),
        );

        let error = find_office_layout(home.path()).unwrap_err().to_string();
        assert!(error.contains("work.projects.blog.directory"), "{error}");

        fs::create_dir_all(home.path().join("repos/blog")).unwrap();
        assert!(find_office_layout(home.path()).is_ok());
    }

    #[test]
    fn opens_no_office_in_the_middle_of_a_migration() {
        let workspace = tempfile::tempdir().unwrap();
        write(&workspace.path().join(OFFICE_CONFIG_FILE), CONFIG);
        fs::create_dir(workspace.path().join(MIGRATION_DIRECTORY)).unwrap();

        let error = find_office_layout(workspace.path()).unwrap_err();

        assert!(matches!(error, WorkspaceError::Migrating(_)));
    }
}
