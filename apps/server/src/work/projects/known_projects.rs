use std::path::PathBuf;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::work::repository::project_repository::ProjectRepository;
use crate::workspace::project_config::ProjectConfig;
use crate::workspace::repository_office::RepositoryOffice;

/// The projects the office works on at one moment. Whoever holds them goes on with the same ones, while
/// another repository may be connected.
#[derive(Debug)]
pub struct KnownProjects {
    pub configs: IndexMap<String, ProjectConfig>,
    pub repositories: IndexMap<String, Arc<ProjectRepository>>,
    /// The office of the repository each project belongs to, in an office home.
    pub offices: IndexMap<String, Arc<RepositoryOffice>>,
    /// Whether every repository of the home could be read, so a project that isn't here is gone.
    pub are_all: bool,
    /// What no agent's command may read.
    pub hidden: Vec<PathBuf>,
}
