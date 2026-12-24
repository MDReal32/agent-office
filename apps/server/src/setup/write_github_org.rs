use std::path::Path;
use std::str::FromStr;

use yaml_edit::{Document, Mapping};

use super::setup_error::SetupError;
use crate::workspace::constants::OFFICE_CONFIG_FILE;

const SIGN_IN_KEY: &str = "sign-in";

const GITHUB_ORG_KEY: &str = "github-org";

/// Sets the GitHub organization whose members may enter in the workspace's `office.yml`, keeping the
/// rest of the file, its comments included, as it was.
pub fn write_github_org(workspace_root: &Path, github_org: &str) -> Result<(), SetupError> {
    let file = workspace_root.join(OFFICE_CONFIG_FILE);
    let unreadable = |problem: String| SetupError::Read {
        file: file.clone(),
        problem,
    };
    let text = std::fs::read_to_string(&file).map_err(|error| unreadable(error.to_string()))?;
    let document = Document::from_str(&text).map_err(|error| unreadable(error.to_string()))?;
    let root = document
        .as_mapping()
        .ok_or_else(|| unreadable("it is no mapping".to_owned()))?;
    match root.get_mapping(SIGN_IN_KEY) {
        Some(sign_in) => sign_in.set(GITHUB_ORG_KEY, github_org),
        None => {
            let sign_in = Mapping::new();
            sign_in.set(GITHUB_ORG_KEY, github_org);
            root.set(SIGN_IN_KEY, sign_in);
        }
    }

    std::fs::write(&file, document.to_string()).map_err(|error| SetupError::Write {
        file: file.clone(),
        problem: error.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::write_github_org;
    use crate::setup::constants::STARTING_OFFICE_CONFIG;
    use crate::workspace::constants::OFFICE_CONFIG_FILE;
    use crate::workspace::load_office_config::load_office_config;

    fn rewritten(text: &str, github_org: &str) -> String {
        let workspace = tempfile::tempdir().unwrap();
        let file = workspace.path().join(OFFICE_CONFIG_FILE);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, text).unwrap();

        write_github_org(workspace.path(), github_org).unwrap();

        let config = load_office_config(workspace.path()).unwrap();
        assert_eq!(config.sign_in.github_org.as_deref(), Some(github_org));
        std::fs::read_to_string(file).unwrap()
    }

    #[test]
    fn adds_the_organization_to_the_starting_config_and_keeps_its_comment() {
        assert_eq!(
            rewritten(STARTING_OFFICE_CONFIG, "example-org"),
            format!("{STARTING_OFFICE_CONFIG}sign-in:\n  github-org: example-org\n")
        );
    }

    #[test]
    fn changes_only_the_organization_that_is_there() {
        let text = "# Ours\ncoordinator:\n  agent: pm # the PM\nsign-in:\n  # Who may enter\n  github-org: old-org\nrooms:\n  lab: [qa]\n";

        assert_eq!(
            rewritten(text, "new-org"),
            text.replace("github-org: old-org", "github-org: new-org")
        );
    }

    #[test]
    fn writes_an_organization_yaml_would_read_as_a_number_or_a_word_as_text() {
        for github_org in ["123", "null", "true", "1e3"] {
            rewritten(STARTING_OFFICE_CONFIG, github_org);
        }
    }

    #[test]
    fn adds_the_organization_after_a_file_without_a_last_line_break() {
        rewritten("coordinator:\n  agent: pm", "example-org");
    }
}
