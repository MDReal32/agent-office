use rusqlite::Connection;

use super::saved_settings::SavedSettings;
use super::setting_key::SettingKey;
use crate::database::run_in_transaction::run_in_transaction;

/// Setup once saved a second Discord bot's token, which nothing reads any more.
const SECOND_BOT_TOKEN: &str = "discord_manager_token";

/// Replaces every saved setting with `settings`: a setting it leaves out is removed.
pub fn save_settings(connection: &mut Connection, settings: &SavedSettings) -> rusqlite::Result<()> {
    run_in_transaction(connection, |transaction| {
        for key in SettingKey::ALL {
            match settings.get(&key) {
                None => {
                    transaction.execute("DELETE FROM settings WHERE name = ?1", [key.name()])?;
                }
                Some(value) => {
                    transaction.execute(
                        "INSERT INTO settings (name, value) VALUES (?1, ?2) ON CONFLICT (name) DO UPDATE SET value = excluded.value",
                        [key.name(), value.as_str()],
                    )?;
                }
            }
        }
        transaction.execute("DELETE FROM settings WHERE name = ?1", [SECOND_BOT_TOKEN])?;

        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use super::{SECOND_BOT_TOKEN, save_settings};
    use crate::database::migrate_database::migrate_database;
    use crate::settings::read_saved_settings::read_saved_settings;
    use crate::settings::saved_settings::SavedSettings;
    use crate::settings::setting_key::SettingKey;

    fn open_test_database() -> Connection {
        let mut connection = Connection::open_in_memory().unwrap();
        migrate_database(&mut connection).unwrap();
        connection
    }

    fn saved(pairs: &[(SettingKey, &str)]) -> SavedSettings {
        pairs.iter().map(|(key, value)| (*key, (*value).to_owned())).collect()
    }

    #[test]
    fn forgets_the_second_bots_token() {
        let mut connection = open_test_database();
        connection
            .execute(
                "INSERT INTO settings (name, value) VALUES (?1, 'old')",
                [SECOND_BOT_TOKEN],
            )
            .unwrap();

        save_settings(&mut connection, &saved(&[])).unwrap();

        let left: i64 = connection
            .query_row("SELECT count(*) FROM settings", [], |row| row.get(0))
            .unwrap();
        assert_eq!(left, 0);
    }

    #[test]
    fn saves_the_settings_and_reads_them_back() {
        let mut connection = open_test_database();
        let settings = saved(&[
            (SettingKey::OfficeUrl, "http://localhost:4100"),
            (SettingKey::ClaudeCredential, "token"),
            (SettingKey::ClaudeToken, "token"),
        ]);

        save_settings(&mut connection, &settings).unwrap();

        assert_eq!(read_saved_settings(&connection).unwrap(), settings);
    }

    #[test]
    fn removes_a_setting_the_new_answers_leave_out() {
        let mut connection = open_test_database();

        save_settings(
            &mut connection,
            &saved(&[
                (SettingKey::ClaudeCredential, "token"),
                (SettingKey::ClaudeToken, "token"),
            ]),
        )
        .unwrap();
        save_settings(&mut connection, &saved(&[(SettingKey::ClaudeCredential, "login")])).unwrap();

        assert_eq!(
            read_saved_settings(&connection).unwrap(),
            saved(&[(SettingKey::ClaudeCredential, "login")])
        );
    }
}
