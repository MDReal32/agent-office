use std::path::{Path, PathBuf};

use super::constants::{HOME_CONFIG_FILE, HOME_RUN_DIRECTORY, HOME_STATE_DIRECTORY, OFFICE_CONFIG_FILE, RUN_DIRECTORY};
use crate::database::constants::DATABASE_FILE_NAME;

/// Where an office keeps its files. In single mode they are in the repository it works in; an office
/// home keeps them beside its repositories.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficeLayout {
    /// The folder whose office this is.
    pub root: PathBuf,
    /// The folder the agents work in, which every path in `office.yml` is relative to.
    pub workspace_root: PathBuf,
    pub config_file: PathBuf,
    pub database_file: PathBuf,
    pub run_directory: PathBuf,
}

impl OfficeLayout {
    pub fn of_workspace(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            workspace_root: root.to_path_buf(),
            config_file: root.join(OFFICE_CONFIG_FILE),
            database_file: root.join(DATABASE_FILE_NAME),
            run_directory: root.join(RUN_DIRECTORY),
        }
    }

    /// An office home, whose agents work in its main repository, or in the home itself while it has none.
    pub fn of_home(root: &Path, main_repository: Option<&str>) -> Self {
        Self {
            root: root.to_path_buf(),
            workspace_root: main_repository.map_or_else(|| root.to_path_buf(), |main| root.join(main)),
            config_file: root.join(HOME_CONFIG_FILE),
            database_file: root.join(HOME_STATE_DIRECTORY).join(DATABASE_FILE_NAME),
            run_directory: root.join(HOME_RUN_DIRECTORY),
        }
    }

    pub fn is_home(&self) -> bool {
        self.config_file == self.root.join(HOME_CONFIG_FILE)
    }

    /// The repository the home's agents work in, once it has one.
    pub fn main_repository(&self) -> Option<&Path> {
        (self.is_home() && self.workspace_root != self.root).then_some(self.workspace_root.as_path())
    }
}
