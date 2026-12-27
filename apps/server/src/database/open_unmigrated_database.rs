use std::path::Path;

use rusqlite::{Connection, OpenFlags};

/// Opens an existing database file as it is, to look into it before the office may start: it neither
/// creates nor migrates it. It isn't opened read-only, because SQLite can't open a database in
/// write-ahead mode that way when the log's files are gone.
pub fn open_unmigrated_database(file: &Path) -> rusqlite::Result<Connection> {
    Connection::open_with_flags(
        file,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
}
