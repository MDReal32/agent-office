use std::path::Path;
use std::str::FromStr;

use yaml_edit::{Document, Mapping};

use super::constants::REPOSITORIES_KEY;
use crate::setup::setup_error::SetupError;

/// Names a repository in a home's `office.yml`, keeping the rest of the file, its comments included, as it
/// was.
pub fn add_home_repository(config_file: &Path, name: &str, github: &str) -> Result<(), SetupError> {
    let unreadable = |problem: String| SetupError::Read {
        file: config_file.to_path_buf(),
        problem,
    };
    let text = std::fs::read_to_string(config_file).map_err(|error| unreadable(error.to_string()))?;
    let document = Document::from_str(&text).map_err(|error| unreadable(error.to_string()))?;
    let root = document
        .as_mapping()
        .ok_or_else(|| unreadable("it is no mapping".to_owned()))?;
    let entry = Mapping::new();
    entry.set("github", github);
    match root.get_mapping(REPOSITORIES_KEY) {
        Some(repositories) => repositories.set(name, entry),
        None => {
            let repositories = Mapping::new();
            repositories.set(name, entry);
            root.set(REPOSITORIES_KEY, repositories);
        }
    }

    std::fs::write(config_file, document.to_string()).map_err(|error| SetupError::Write {
        file: config_file.to_path_buf(),
        problem: error.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::add_home_repository;
    use crate::workspace::load_office_config::load_office_config;

    const HOME: &str = "# The office itself\noffice:\n  name: Example Office\n\ncoordinator:\n  agent: coordinator\n";

    fn add_to(text: &str) -> String {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("office.yml");
        std::fs::write(&file, text).unwrap();

        add_home_repository(&file, "blog", "example-org/blog").unwrap();

        let config = load_office_config(&file).unwrap();
        assert_eq!(config.repos["blog"].github, "example-org/blog");
        std::fs::read_to_string(&file).unwrap()
    }

    #[test]
    fn adds_a_repository_after_the_others_and_leaves_the_rest_as_it_was() {
        let before = format!("{HOME}\n# By their folder's name\nrepos:\n  shop:\n    github: example-org/shop\n");

        assert_eq!(
            add_to(&before),
            format!("{before}  blog:\n    github: example-org/blog\n")
        );
    }

    #[test]
    fn adds_the_first_repository() {
        let after = add_to(HOME);

        assert!(after.starts_with(HOME), "{after}");
    }

    #[test]
    fn adds_a_repository_to_a_list_in_one_line() {
        add_to(&format!("{HOME}repos: {{shop: {{github: example-org/shop}}}}\n"));
    }
}
