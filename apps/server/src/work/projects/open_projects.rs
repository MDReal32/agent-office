use std::path::Path;
use std::sync::Arc;

use indexmap::IndexMap;

use super::known_projects::KnownProjects;
use super::project_places::ProjectPlaces;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::steps::find_hidden_paths::find_hidden_paths;
use crate::workspace::find_project_directory::find_project_directory;
use crate::workspace::project_config::ProjectConfig;
use crate::workspace::repository_office::RepositoryOffice;

/// Opens the repository of each project. One that is `open` already stays the same, since agents may be
/// at work in it and wait for each other there.
pub fn open_projects(
    places: &ProjectPlaces,
    configs: IndexMap<String, ProjectConfig>,
    offices: IndexMap<String, Arc<RepositoryOffice>>,
    are_all: bool,
    open: &IndexMap<String, Arc<ProjectRepository>>,
) -> KnownProjects {
    let repositories: IndexMap<String, Arc<ProjectRepository>> = configs
        .iter()
        .map(|(name, config)| {
            let repository = open
                .get(name)
                .cloned()
                .unwrap_or_else(|| Arc::new(open_repository(places, name, config)));

            (name.clone(), repository)
        })
        .collect();
    let checkouts: Vec<&Path> = [places.office_root.as_path(), places.workspace_root.as_path()]
        .into_iter()
        .chain(
            repositories
                .values()
                .map(|repository| repository.project_directory.as_path()),
        )
        .collect();

    KnownProjects {
        hidden: find_hidden_paths(&places.environment, &checkouts),
        configs,
        repositories,
        offices,
        are_all,
    }
}

fn open_repository(places: &ProjectPlaces, name: &str, config: &ProjectConfig) -> ProjectRepository {
    ProjectRepository {
        name: name.to_owned(),
        config: config.clone(),
        project_directory: find_project_directory(
            &places.office_root,
            &places.workspace_root,
            name,
            config.directory.as_deref(),
        ),
        folder: places.work_directory.join(name),
        programs: places.programs.clone(),
        hub_lock: tokio::sync::Mutex::default(),
        worktrees: config.worktrees.unwrap_or(places.worktrees),
        shared_folder: Arc::default(),
    }
}
