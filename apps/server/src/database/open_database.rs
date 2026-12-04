use std::path::Path;

use rusqlite::Connection;

use super::migrate_database::migrate_database;

/// Opens a database file and migrates it, and answers it and the schema version it was at before, 0
/// for a new one.
pub fn open_database(file: &Path) -> rusqlite::Result<(Connection, usize)> {
    let mut connection = Connection::open(file)?;
    connection.pragma_update(None, "foreign_keys", "ON")?;
    connection.pragma_update(None, "journal_mode", "WAL")?;
    let start_version = migrate_database(&mut connection)?;

    Ok((connection, start_version))
}
