use std::path::Path;

use super::constants::HOME_CONFIG_FILE;
use super::load_office_config::load_office_config;
use super::office_layout::OfficeLayout;
use super::workspace_error::WorkspaceError;

/// Where the office home at `root` keeps its files, with the main repository its `office.yml` names.
pub fn read_home_layout(root: &Path) -> Result<OfficeLayout, WorkspaceError> {
    let config_file = root.join(HOME_CONFIG_FILE);
    let main = load_office_config(&config_file)?
        .multirepo
        .and_then(|multirepo| multirepo.main);
    if let Some(main) = main.as_ref().filter(|main| !root.join(main).is_dir()) {
        return Err(WorkspaceError::ConfigInvalid {
            config_file,
            problem: format!("multirepo.main: there is no folder {main} here"),
        });
    }

    Ok(OfficeLayout::of_home(root, main.as_deref()))
}
