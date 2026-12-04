use rusqlite::{Connection, OptionalExtension};

use super::migrations::MIGRATIONS;
use super::run_in_transaction::run_in_transaction;

/// Brings the database's schema up to the newest version, each migration in a transaction of its own,
/// and answers the version it was at before, 0 for a new database.
pub fn migrate_database(connection: &mut Connection) -> rusqlite::Result<usize> {
    connection.execute_batch("CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL)")?;
    let version: Option<i64> = connection
        .query_row("SELECT version FROM schema_version", [], |row| row.get(0))
        .optional()?;
    if version.is_none() {
        connection.execute("INSERT INTO schema_version (version) VALUES (0)", [])?;
    }
    let start_version = usize::try_from(version.unwrap_or(0)).unwrap_or(0);

    for (index, migration) in MIGRATIONS.iter().enumerate().skip(start_version) {
        run_in_transaction(connection, |transaction| {
            transaction.execute_batch(migration)?;
            transaction.execute(
                "UPDATE schema_version SET version = ?1",
                [i64::try_from(index + 1).unwrap_or(i64::MAX)],
            )?;
            Ok::<_, rusqlite::Error>(())
        })?;
    }

    Ok(start_version)
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use super::migrate_database;
    use crate::database::migrations::MIGRATIONS;

    #[test]
    fn creates_the_schema_once_and_then_leaves_it() {
        let mut connection = Connection::open_in_memory().unwrap();

        assert_eq!(migrate_database(&mut connection).unwrap(), 0);
        assert_eq!(migrate_database(&mut connection).unwrap(), MIGRATIONS.len());
        let tables: i64 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name IN ('settings', 'access_tokens', 'hires')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(tables, 3);
    }
}
