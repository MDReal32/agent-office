use rusqlite::Connection;

use super::saved_settings::SavedSettings;
use super::setting_key::SettingKey;

/// The settings saved in the database, leaving out any name the office doesn't know.
pub fn read_saved_settings(connection: &Connection) -> rusqlite::Result<SavedSettings> {
    let mut statement = connection.prepare("SELECT name, value FROM settings")?;
    let rows = statement.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?;
    let mut settings = SavedSettings::new();
    for row in rows {
        let (name, value) = row?;
        if let Some(key) = SettingKey::ALL.into_iter().find(|key| key.name() == name) {
            settings.insert(key, value);
        }
    }

    Ok(settings)
}
