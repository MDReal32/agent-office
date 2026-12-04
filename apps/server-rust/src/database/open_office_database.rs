use std::path::Path;
use std::sync::{Arc, Mutex};

use super::database_error::DatabaseError;
use super::office_database::OfficeDatabase;
use super::open_database::open_database;
use super::restrict_to_owner::restrict_to_owner;

/// Opens and migrates the office's database, readable by its owner only.
pub fn open_office_database(file: &Path) -> Result<OfficeDatabase, DatabaseError> {
    let (connection, _) = open_database(file)?;
    restrict_to_owner(file)?;

    Ok(Arc::new(Mutex::new(connection)))
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::open_office_database;
    use crate::database::constants::DATABASE_FILE_NAME;

    #[test]
    fn keeps_the_database_readable_by_its_owner_only() {
        let workspace = tempfile::tempdir().unwrap();
        let file = workspace.path().join(DATABASE_FILE_NAME);

        open_office_database(&file).unwrap();

        let mode = std::fs::metadata(&file).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
}
