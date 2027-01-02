use std::path::Path;

use rusqlite::{Connection, params};

use super::constants::DATABASE_BUSY_TIMEOUT;
use crate::database::open_unmigrated_database::open_unmigrated_database;
use crate::work::service::constants::PAUSED;

/// Pauses or resumes the office of a database, which looks there every few seconds.
pub fn set_paused(database_file: &Path, is_paused: bool) -> rusqlite::Result<()> {
    let connection: Connection = open_unmigrated_database(database_file)?;
    connection.busy_timeout(DATABASE_BUSY_TIMEOUT)?;
    connection.execute(
        "INSERT OR REPLACE INTO work_values (name, value) VALUES (?1, ?2)",
        params![PAUSED, is_paused.to_string()],
    )?;

    Ok(())
}
