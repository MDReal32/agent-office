use indexmap::IndexMap;

use super::is_workspace_path::is_workspace_path;
use super::project_config::ProjectConfig;
use super::repository_office::RepositoryOffice;

/// What a repository's office works on: the projects its `office.yml` names, or the repository itself
/// under its own name. Each has its folder written out, and none may be outside the repository.
pub fn read_repository_projects(office: &RepositoryOffice) -> Result<IndexMap<String, ProjectConfig>, String> {
    let work = &office.config.work;
    let mut projects = work.projects.clone();
    if projects.is_empty() {
        projects.insert(office.name.clone(), ProjectConfig::default());
    }
    for (name, project) in &mut projects {
        let directory = match project.directory.as_deref() {
            None => office.root.clone(),
            Some(directory) if is_workspace_path(directory) => office.root.join(directory),
            Some(_) => {
                return Err(format!(
                    "work.projects.{name}.directory: must be inside the repository, since each repository here has an office of its own"
                ));
            }
        };
        project.directory = Some(directory.to_string_lossy().into_owned());
        project.worktrees = project.worktrees.or(Some(work.worktrees));
    }

    Ok(projects)
}
