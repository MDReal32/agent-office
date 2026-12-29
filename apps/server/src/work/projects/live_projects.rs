use std::sync::{Arc, PoisonError, RwLock};

use indexmap::IndexMap;

use super::known_projects::KnownProjects;
use super::open_projects::open_projects;
use super::project_places::ProjectPlaces;
use crate::workspace::project_config::ProjectConfig;
use crate::workspace::repository_office::RepositoryOffice;

/// The office's projects, which may become more while it runs.
#[derive(Debug)]
pub struct LiveProjects {
    places: ProjectPlaces,
    known: RwLock<Arc<KnownProjects>>,
}

impl LiveProjects {
    pub fn open(
        places: ProjectPlaces,
        configs: IndexMap<String, ProjectConfig>,
        offices: IndexMap<String, Arc<RepositoryOffice>>,
        are_all: bool,
    ) -> Self {
        let known = open_projects(&places, configs, offices, are_all, &IndexMap::new());

        Self {
            places,
            known: RwLock::new(Arc::new(known)),
        }
    }

    pub fn current(&self) -> Arc<KnownProjects> {
        self.known.read().unwrap_or_else(PoisonError::into_inner).clone()
    }

    pub fn replace(
        &self,
        configs: IndexMap<String, ProjectConfig>,
        offices: IndexMap<String, Arc<RepositoryOffice>>,
        are_all: bool,
    ) {
        let mut known = self.known.write().unwrap_or_else(PoisonError::into_inner);
        *known = Arc::new(open_projects(
            &self.places,
            configs,
            offices,
            are_all,
            &known.repositories,
        ));
    }
}
