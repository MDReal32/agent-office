use std::path::Path;

use crate::database::constants::DATABASE_FILE_NAME;
use crate::database::database_error::DatabaseError;
use crate::database::open_database::open_database;
use crate::settings::read_saved_settings::read_saved_settings;
use crate::settings::saved_settings::SavedSettings;

/// The settings saved in the workspace's database, or none when setup never created it. It never
/// creates the database itself.
pub fn read_workspace_settings(workspace_root: &Path) -> Result<SavedSettings, DatabaseError> {
    let database_file = workspace_root.join(DATABASE_FILE_NAME);
    if !database_file.exists() {
        return Ok(SavedSettings::new());
    }
    let (connection, _) = open_database(&database_file)?;

    Ok(read_saved_settings(&connection)?)
}
