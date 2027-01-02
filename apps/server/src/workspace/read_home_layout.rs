use std::path::Path;

use super::constants::{HOME_CONFIG_FILE, REPOSITORIES_DIRECTORY};
use super::load_office_config::load_office_config;
use super::office_layout::OfficeLayout;
use super::refuse_shared_directory::refuse_shared_directory;
use super::workspace_error::WorkspaceError;

/// Where the office home at `root` keeps its files, with the main repository its `office.yml` names.
pub fn read_home_layout(root: &Path) -> Result<OfficeLayout, WorkspaceError> {
    let config_file = root.join(HOME_CONFIG_FILE);
    let config = load_office_config(&config_file)?;
    let missing = config
        .repos
        .keys()
        .find(|name| !root.join(REPOSITORIES_DIRECTORY).join(name).is_dir());
    if let Some(name) = missing {
        return Err(WorkspaceError::ConfigInvalid {
            config_file,
            problem: format!("repos.{name}: there is no folder {REPOSITORIES_DIRECTORY}/{name} here"),
        });
    }
    let main = config.multirepo.and_then(|multirepo| multirepo.main);
    if let Some(main) = main.as_ref().filter(|main| !root.join(main).is_dir()) {
        return Err(WorkspaceError::ConfigInvalid {
            config_file,
            problem: format!("multirepo.main: there is no folder {main} here"),
        });
    }

    let layout = OfficeLayout::of_home(root, main.as_deref());
    refuse_shared_directory(&layout, &config.work.projects)
        .map_err(|problem| WorkspaceError::ConfigInvalid { config_file, problem })?;

    Ok(layout)
}
