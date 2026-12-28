use std::path::PathBuf;

use super::office_config::OfficeConfig;

/// The office of one repository in a home: its own `office.yml`, coordinator and agents, as if the
/// repository had an office to itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryOffice {
    /// What the home calls the repository, which is its folder in `repos/`.
    pub name: String,
    pub root: PathBuf,
    /// Where the repository's coordinator is drawn and talks: the office's own desk for the coordinator when
    /// the repository is the home's only one, and one with the repository's name beside a master.
    pub coordinator_desk: String,
    pub config: OfficeConfig,
}

impl RepositoryOffice {
    pub fn agents_directory(&self) -> PathBuf {
        self.root.join(&self.config.agents)
    }
}
