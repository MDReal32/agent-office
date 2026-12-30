use std::path::{Path, PathBuf};

use crate::database::database_error::DatabaseError;
use crate::database::open_unmigrated_database::open_unmigrated_database;
use crate::database::restrict_to_owner::restrict_to_owner;

/// Copies the office's database beside it, before a new version may change how it is laid out.
pub fn save_database(database_file: &Path) -> Result<PathBuf, DatabaseError> {
    let copy = database_file.with_extension("before-update.db");
    if copy.exists() {
        std::fs::remove_file(&copy).map_err(|source| DatabaseError::Restrict {
            file: copy.clone(),
            source,
        })?;
    }
    open_unmigrated_database(database_file)?.execute("VACUUM INTO ?1", [copy.to_string_lossy()])?;
    restrict_to_owner(&copy)?;

    Ok(copy)
}
