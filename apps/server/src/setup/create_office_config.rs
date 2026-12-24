use std::path::Path;

use super::constants::STARTING_OFFICE_CONFIG;
use super::setup_error::SetupError;
use crate::workspace::constants::OFFICE_CONFIG_FILE;

/// Writes the starting `office.yml` into a workspace that has none.
pub fn create_office_config(workspace_root: &Path) -> Result<(), SetupError> {
    let file = workspace_root.join(OFFICE_CONFIG_FILE);
    let failed = |error: std::io::Error| SetupError::Write {
        file: file.clone(),
        problem: error.to_string(),
    };
    if let Some(directory) = file.parent() {
        std::fs::create_dir_all(directory).map_err(failed)?;
    }

    std::fs::write(&file, STARTING_OFFICE_CONFIG).map_err(failed)
}

#[cfg(test)]
mod tests {
    use super::create_office_config;
    use crate::workspace::load_office_config::load_office_config;

    #[test]
    fn writes_a_config_the_office_reads() {
        let workspace = tempfile::tempdir().unwrap();

        create_office_config(workspace.path()).unwrap();

        let config = load_office_config(workspace.path()).unwrap();
        assert_eq!(config.coordinator.agent, "coordinator");
        assert!(config.rooms.is_empty());
        assert_eq!(config.sign_in.github_org, None);
    }
}
