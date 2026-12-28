use std::path::{Path, PathBuf};

use crate::workspace::home_offices::HomeOffices;

/// The folders whose git history belongs into the brief: a home's repositories, since the home's own
/// history tells nothing of the company, or else the workspace itself.
pub fn list_studied_repositories(home: &HomeOffices, workspace_root: &Path) -> Vec<PathBuf> {
    if home.offices.is_empty() {
        return vec![workspace_root.to_path_buf()];
    }

    home.offices.iter().map(|office| office.root.clone()).collect()
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use super::list_studied_repositories;
    use crate::workspace::home_offices::HomeOffices;
    use crate::workspace::repository_office::RepositoryOffice;

    #[test]
    fn takes_a_homes_repositories_or_else_the_workspace() {
        let home = HomeOffices {
            offices: vec![Arc::new(RepositoryOffice {
                name: "shop".to_owned(),
                root: PathBuf::from("/home/repos/shop"),
                coordinator_desk: "coordinator".to_owned(),
                config: serde_json::from_str(r#"{"coordinator": {"agent": "coordinator"}}"#).unwrap(),
            })],
            ..HomeOffices::default()
        };

        assert_eq!(
            list_studied_repositories(&home, Path::new("/home")),
            [Path::new("/home/repos/shop")]
        );
        assert_eq!(
            list_studied_repositories(&HomeOffices::default(), Path::new("/shop")),
            [Path::new("/shop")]
        );
    }
}
