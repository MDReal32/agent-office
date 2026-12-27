use std::fs::File;
use std::path::Path;

use crate::database::constants::{DATABASE_FILE_NAME, DATABASE_FILE_SUFFIXES};

/// Copies a closed database with the files SQLite may have left beside it. Answers whether there is
/// one.
pub fn copy_database(from: &Path, to: &Path) -> std::io::Result<bool> {
    for suffix in DATABASE_FILE_SUFFIXES {
        let file_name = format!("{DATABASE_FILE_NAME}{suffix}");
        if from.join(&file_name).is_file() {
            std::fs::copy(from.join(&file_name), to.join(&file_name))?;
            File::open(to.join(&file_name))?.sync_all()?;
        }
    }

    Ok(to.join(DATABASE_FILE_NAME).is_file())
}
