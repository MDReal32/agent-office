use std::path::PathBuf;

use super::office_config::OfficeConfig;

/// The office of one repository in a home: its own `office.yml`, coordinator and agents, as if the
/// repository had an office to itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryOffice {
    /// What the home calls the repository, which is its folder in `repos/`.
    pub name: String,
    pub root: PathBuf,
    pub config: OfficeConfig,
}

impl RepositoryOffice {
    /// Where the repository's coordinator is drawn and talks. The home has one of its own, so the
    /// repository's name tells them apart.
    pub fn coordinator_desk(&self) -> String {
        format!("{}-coordinator", self.name)
    }

    pub fn agents_directory(&self) -> PathBuf {
        self.root.join(&self.config.agents)
    }
}
