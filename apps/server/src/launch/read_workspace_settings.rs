use std::path::Path;

use crate::database::constants::DATABASE_FILE_NAME;
use crate::database::database_error::DatabaseError;
use crate::database::open_unmigrated_database::open_unmigrated_database;
use crate::settings::read_saved_settings::read_saved_settings;
use crate::settings::saved_settings::SavedSettings;

const SETTINGS_TABLE: &str = "settings";

/// The settings saved in the workspace's database, or none when setup never saved any. It neither
/// creates nor migrates the database, so an office that refuses to start leaves it as it was.
pub fn read_workspace_settings(workspace_root: &Path) -> Result<SavedSettings, DatabaseError> {
    let database_file = workspace_root.join(DATABASE_FILE_NAME);
    if !database_file.exists() {
        return Ok(SavedSettings::new());
    }
    let connection = open_unmigrated_database(&database_file)?;
    if !connection.table_exists(None, SETTINGS_TABLE)? {
        return Ok(SavedSettings::new());
    }

    Ok(read_saved_settings(&connection)?)
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use super::read_workspace_settings;
    use crate::database::constants::DATABASE_FILE_NAME;
    use crate::settings::setting_key::SettingKey;

    #[test]
    fn leaves_a_database_from_before_the_settings_as_it_was() {
        let workspace = tempfile::tempdir().unwrap();
        let file = workspace.path().join(DATABASE_FILE_NAME);
        Connection::open(&file)
            .unwrap()
            .execute_batch(
                "PRAGMA journal_mode = WAL;
                 CREATE TABLE schema_version (version INTEGER NOT NULL);
                 INSERT INTO schema_version VALUES (1);",
            )
            .unwrap();
        let before = std::fs::read(&file).unwrap();

        assert!(read_workspace_settings(workspace.path()).unwrap().is_empty());

        assert_eq!(std::fs::read(&file).unwrap(), before);
    }

    #[test]
    fn reads_the_settings_of_an_older_database_without_migrating_it() {
        let workspace = tempfile::tempdir().unwrap();
        let file = workspace.path().join(DATABASE_FILE_NAME);
        Connection::open(&file)
            .unwrap()
            .execute_batch(
                "PRAGMA journal_mode = WAL;
                 CREATE TABLE settings (name TEXT PRIMARY KEY, value TEXT NOT NULL);
                 INSERT INTO settings VALUES ('github_client_id', 'Iv1.app');",
            )
            .unwrap();
        let before = std::fs::read(&file).unwrap();

        let settings = read_workspace_settings(workspace.path()).unwrap();

        assert_eq!(settings.get(&SettingKey::GithubClientId).unwrap(), "Iv1.app");
        assert_eq!(std::fs::read(&file).unwrap(), before);
    }
}
