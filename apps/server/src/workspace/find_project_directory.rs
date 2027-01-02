use std::path::{Path, PathBuf};

use super::constants::REPOSITORIES_DIRECTORY;
use super::is_office_home::is_office_home;

/// The checkout of the project called `name`. A `directory` is relative to the workspace. Without one it is
/// the workspace itself, but in an office home the repository of the project's name, when there is one.
pub fn find_project_directory(
    office_root: &Path,
    workspace_root: &Path,
    name: &str,
    directory: Option<&str>,
) -> PathBuf {
    if let Some(directory) = directory {
        return workspace_root.join(directory);
    }
    let own_repository = office_root.join(REPOSITORIES_DIRECTORY).join(name);
    if is_office_home(office_root) && own_repository.is_dir() {
        return own_repository;
    }

    workspace_root.to_path_buf()
}

#[cfg(test)]
mod tests {
    use super::find_project_directory;
    use crate::workspace::constants::HOME_CONFIG_FILE;

    #[test]
    fn gives_each_project_of_a_home_the_repository_of_its_name() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path();
        for name in ["shop", "blog"] {
            std::fs::create_dir_all(root.join("repos").join(name)).unwrap();
        }
        let main = root.join("repos/shop");
        let find = |name: &str, directory: Option<&str>| find_project_directory(root, &main, name, directory);

        assert_eq!(find("blog", None), main);

        std::fs::write(root.join(HOME_CONFIG_FILE), "multirepo: {}\n").unwrap();
        assert_eq!(find("shop", None), main);
        assert_eq!(find("blog", None), root.join("repos/blog"));
        assert_eq!(find("renamed", None), main);
        assert_eq!(find("blog", Some("../shop")), main.join("../shop"));
    }
}
