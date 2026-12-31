use std::path::Path;
use std::str::FromStr;

use yaml_edit::Document;

use super::constants::REPOSITORIES_KEY;
use super::disconnect_error::DisconnectError;
use crate::setup::setup_error::SetupError;

/// Takes a repository's name out of a home's `office.yml`, keeping the rest of the file, its comments
/// included, as it was. The list goes with its last name.
pub fn remove_home_repository(config_file: &Path, name: &str) -> Result<(), DisconnectError> {
    let unreadable = |problem: String| SetupError::Read {
        file: config_file.to_path_buf(),
        problem,
    };
    let text = std::fs::read_to_string(config_file).map_err(|error| unreadable(error.to_string()))?;
    let document = Document::from_str(&text).map_err(|error| unreadable(error.to_string()))?;
    let root = document
        .as_mapping()
        .ok_or_else(|| unreadable("it is no mapping".to_owned()))?;
    let not_connected = || DisconnectError::NotConnected(name.to_owned());
    let repositories = root.get_mapping(REPOSITORIES_KEY).ok_or_else(not_connected)?;
    repositories.remove(name).ok_or_else(not_connected)?;
    if repositories.is_empty() {
        root.remove(REPOSITORIES_KEY);
    }

    std::fs::write(config_file, document.to_string()).map_err(|error| SetupError::Write {
        file: config_file.to_path_buf(),
        problem: error.to_string(),
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use tempfile::TempDir;

    use super::remove_home_repository;
    use crate::connect::disconnect_error::DisconnectError;
    use crate::workspace::load_office_config::load_office_config;

    const HOME: &str = "# The office itself\noffice:\n  name: Example Office\n\ncoordinator:\n  agent: coordinator\n";

    const SHOP: &str = "  shop:\n    github: example-org/shop\n";

    const BLOG: &str = "  # Tells about the shop\n  blog:\n    github: example-org/blog # the newest\n";

    fn write(text: &str) -> (TempDir, PathBuf) {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("office.yml");
        std::fs::write(&file, text).unwrap();

        (folder, file)
    }

    #[test]
    fn removes_one_repository_and_leaves_the_other_and_the_comments_as_they_were() {
        let (_folder, file) = write(&format!("{HOME}\n# By their folder's name\nrepos:\n{SHOP}{BLOG}"));

        remove_home_repository(&file, "shop").unwrap();

        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            format!("{HOME}\n# By their folder's name\nrepos:\n{BLOG}")
        );
        let config = load_office_config(&file).unwrap();
        assert_eq!(config.repos.keys().collect::<Vec<_>>(), ["blog"]);
    }

    #[test]
    fn removes_the_list_with_its_last_repository() {
        let (_folder, file) = write(&format!("{HOME}\n# By their folder's name\nrepos:\n{BLOG}"));

        remove_home_repository(&file, "blog").unwrap();

        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            format!("{HOME}\n# By their folder's name\n")
        );
        assert!(load_office_config(&file).unwrap().repos.is_empty());
    }

    #[test]
    fn removes_a_repository_from_a_list_in_one_line() {
        let (_folder, file) = write(&format!(
            "{HOME}repos: {{shop: {{github: example-org/shop}}, blog: {{github: example-org/blog}}}}\n"
        ));

        remove_home_repository(&file, "shop").unwrap();

        let config = load_office_config(&file).unwrap();
        assert_eq!(config.repos.keys().collect::<Vec<_>>(), ["blog"]);
    }

    #[test]
    fn refuses_a_name_the_office_does_not_have_and_changes_nothing() {
        for before in [format!("{HOME}repos:\n{SHOP}"), HOME.to_owned()] {
            let (_folder, file) = write(&before);

            let refused = remove_home_repository(&file, "blog").unwrap_err();

            assert!(
                matches!(&refused, DisconnectError::NotConnected(name) if name == "blog"),
                "{refused}"
            );
            assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
        }
    }
}
