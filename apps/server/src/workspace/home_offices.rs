use std::sync::Arc;

use indexmap::IndexMap;

use super::office_config::OfficeConfig;
use super::project_config::ProjectConfig;
use super::repository_office::RepositoryOffice;

/// The offices of a home's repositories, and what they work on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HomeOffices {
    pub offices: Vec<Arc<RepositoryOffice>>,
    /// Every project of every repository, in the order of the home's file.
    pub projects: IndexMap<String, ProjectConfig>,
    /// Which office a project belongs to.
    pub by_project: IndexMap<String, Arc<RepositoryOffice>>,
    /// The repositories nothing can be done in, each with why.
    pub broken: IndexMap<String, String>,
}

impl HomeOffices {
    /// Whether a master coordinator talks with the owner here, above the repositories' own coordinators.
    pub fn has_master(&self, config: &OfficeConfig) -> bool {
        self.only_office().is_none() && !config.repos.is_empty()
    }

    /// The office of the home's only repository, whose coordinator talks with the owner itself.
    pub fn only_office(&self) -> Option<&Arc<RepositoryOffice>> {
        match self.offices.as_slice() {
            [office] if self.broken.is_empty() => Some(office),
            _ => None,
        }
    }
}
