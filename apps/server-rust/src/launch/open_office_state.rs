use std::path::Path;
use std::sync::{Arc, PoisonError};

use super::launch_error::LaunchError;
use crate::app::office_state::OfficeState;
use crate::database::constants::DATABASE_FILE_NAME;
use crate::database::database_error::DatabaseError;
use crate::database::open_office_database::open_office_database;
use crate::settings::environment::Environment;
use crate::settings::read_saved_settings::read_saved_settings;
use crate::settings::resolve_office_settings::resolve_office_settings;
use crate::workspace::load_office_config::load_office_config;

/// Reads what the routes share: the workspace's `office.yml`, its database, opened and migrated, and
/// the settings saved there with the environment's overrides.
pub fn open_office_state(workspace_root: &Path, environment: &Environment) -> Result<OfficeState, LaunchError> {
    let config = load_office_config(workspace_root)?;
    let database = open_office_database(&workspace_root.join(DATABASE_FILE_NAME))?;
    let saved = {
        let connection = database.lock().unwrap_or_else(PoisonError::into_inner);
        read_saved_settings(&connection).map_err(DatabaseError::from)?
    };
    let settings = resolve_office_settings(&saved, environment)?;

    Ok(OfficeState {
        workspace_root: Arc::new(workspace_root.to_path_buf()),
        config: Arc::new(config),
        settings: Arc::new(settings),
        database,
    })
}
