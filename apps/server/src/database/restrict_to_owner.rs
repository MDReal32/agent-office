use std::path::Path;

use super::constants::DATABASE_FILE_SUFFIXES;
use super::database_error::DatabaseError;
use super::restrict_file_to_owner::restrict_file_to_owner as restrict_file;

/// Lets only the user who runs the office read and write the database's files.
pub fn restrict_to_owner(database_file: &Path) -> Result<(), DatabaseError> {
    for suffix in DATABASE_FILE_SUFFIXES {
        let mut name = database_file.as_os_str().to_owned();
        name.push(suffix);
        let file = Path::new(&name);
        if !file.exists() {
            continue;
        }
        restrict_file(file).map_err(|source| DatabaseError::Restrict {
            file: file.to_path_buf(),
            source,
        })?;
    }

    Ok(())
}
