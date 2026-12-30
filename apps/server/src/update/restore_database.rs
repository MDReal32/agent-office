use std::path::Path;

use rusqlite::Connection;

use crate::database::constants::DATABASE_FILE_SUFFIXES;
use crate::database::database_error::DatabaseError;
use crate::database::open_unmigrated_database::open_unmigrated_database;
use crate::launch::remove_if_there::remove_if_there;

/// Puts the saved database back when a new version changed how it is laid out, which the version before
/// couldn't read. Otherwise the database stays, with whatever was written meanwhile. The office must
/// have ended.
pub fn restore_database(database_file: &Path, saved: &Path) -> Result<(), DatabaseError> {
    if read_layout(database_file)? == read_layout(saved)? {
        return Ok(());
    }
    let restrict = |source| DatabaseError::Restrict {
        file: database_file.to_path_buf(),
        source,
    };
    for suffix in DATABASE_FILE_SUFFIXES.iter().filter(|suffix| !suffix.is_empty()) {
        let mut name = database_file.as_os_str().to_owned();
        name.push(suffix);
        remove_if_there(Path::new(&name)).map_err(restrict)?;
    }

    std::fs::rename(saved, database_file).map_err(restrict)
}

fn read_layout(file: &Path) -> rusqlite::Result<i64> {
    let connection: Connection = open_unmigrated_database(file)?;

    connection.query_row("SELECT version FROM schema_version", [], |row| row.get(0))
}

#[cfg(test)]
mod tests {
    use super::restore_database;
    use crate::database::open_unmigrated_database::open_unmigrated_database;
    use crate::update::save_database::save_database;

    fn office_after(change: &str) -> (i64, i64) {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("agent-office.db");
        rusqlite::Connection::open(&file)
            .unwrap()
            .execute_batch(
                "PRAGMA journal_mode = WAL; CREATE TABLE schema_version (version INTEGER); \
                 INSERT INTO schema_version VALUES (3); CREATE TABLE words (word TEXT); \
                 INSERT INTO words VALUES ('before');",
            )
            .unwrap();
        let saved = save_database(&file).unwrap();
        open_unmigrated_database(&file).unwrap().execute_batch(change).unwrap();

        restore_database(&file, &saved).unwrap();

        let connection = open_unmigrated_database(&file).unwrap();
        let read = |query| connection.query_row(query, [], |row| row.get(0)).unwrap();
        (
            read("SELECT version FROM schema_version"),
            read("SELECT count(*) FROM words"),
        )
    }

    #[test]
    fn puts_a_database_back_that_a_new_version_laid_out_anew() {
        let change = "UPDATE schema_version SET version = 4; DELETE FROM words;";

        assert_eq!(office_after(change), (3, 1));
    }

    #[test]
    fn keeps_what_was_written_when_the_layout_is_the_same() {
        assert_eq!(office_after("INSERT INTO words VALUES ('meanwhile')"), (3, 2));
    }
}
