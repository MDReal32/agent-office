use std::collections::HashMap;
use std::path::PathBuf;

use indexmap::IndexMap;

use super::find_project_directory::find_project_directory;
use super::office_layout::OfficeLayout;
use super::project_config::ProjectConfig;

/// Refuses two projects of an office home that would work in the same repository: each would push its
/// work into the other's.
pub fn refuse_shared_directory(
    layout: &OfficeLayout,
    projects: &IndexMap<String, ProjectConfig>,
) -> Result<(), String> {
    let mut owners: HashMap<PathBuf, &str> = HashMap::new();
    for (name, project) in projects {
        let directory =
            find_project_directory(&layout.root, &layout.workspace_root, name, project.directory.as_deref());
        let directory = directory.canonicalize().unwrap_or(directory);
        if let Some(owner) = owners.insert(directory.clone(), name) {
            return Err(format!(
                "work.projects.{name}.directory: this project and {owner} would both work in {}; put its repository in repos/{name}, or name its folder here",
                directory.display()
            ));
        }
    }

    Ok(())
}
