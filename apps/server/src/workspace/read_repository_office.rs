use std::path::Path;

use serde_norway::Value;

use super::constants::{DEFAULT_COORDINATOR, OFFICE_CONFIG_FILE};
use super::coordinator_config::CoordinatorConfig;
use super::load_office_config::load_office_config;
use super::office_config::OfficeConfig;
use super::repository_office::RepositoryOffice;
use super::work_config::WorkConfig;
use super::workspace_error::WorkspaceError;

/// A repository's office as its own `office.yml` describes it, or as the office has it by default while it has
/// none. The models and worktrees it doesn't name are the home's.
pub fn read_repository_office(
    name: &str,
    root: &Path,
    coordinator_desk: String,
    home: &WorkConfig,
) -> Result<RepositoryOffice, WorkspaceError> {
    let file = root.join(OFFICE_CONFIG_FILE);
    let mut config = if file.exists() {
        load_office_config(&file)?
    } else {
        OfficeConfig::with_coordinator(CoordinatorConfig {
            agent: DEFAULT_COORDINATOR.to_owned(),
            ..CoordinatorConfig::default()
        })
    };
    let own = std::fs::read_to_string(&file)
        .ok()
        .and_then(|text| serde_norway::from_str::<Value>(&text).ok())
        .and_then(|document| document.get("work").cloned())
        .unwrap_or_default();
    let is_named = |setting: &str| own.get(setting).is_some();
    if !is_named("model") {
        config.work.model.clone_from(&home.model);
        if !is_named("backup-model") {
            config.work.backup_model.clone_from(&home.backup_model);
        }
    }
    if !is_named("effort") {
        config.work.effort = home.effort;
    }
    if !is_named("worktrees") {
        config.work.worktrees = home.worktrees;
    }

    Ok(RepositoryOffice {
        name: name.to_owned(),
        root: root.to_path_buf(),
        coordinator_desk,
        config,
    })
}
