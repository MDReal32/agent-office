use std::path::Path;

use crate::database::constants::{DATABASE_FILE_NAME, DATABASE_FILE_SUFFIXES};
use crate::multirepo::copy_database::copy_database;
use crate::multirepo::migration_journal::MigrationJournal;
use crate::multirepo::multirepo_error::MultirepoError;
use crate::multirepo::set_paused::set_paused;

/// Gives the home the office's database, with its queue, chats and ideas. The home gets a copy, and
/// the original is kept untouched until the home's office is open. `is_resumed` ends the pause the
/// migration began. Answers whether there is a database.
pub fn move_database(
    repository: &Path,
    state: &Path,
    is_resumed: bool,
    journal: &mut MigrationJournal,
) -> Result<bool, MultirepoError> {
    if !copy_database(repository, state)? {
        return Ok(false);
    }
    for suffix in DATABASE_FILE_SUFFIXES {
        let file = repository.join(format!("{DATABASE_FILE_NAME}{suffix}"));
        if file.is_file() {
            journal.set_aside(&file)?;
        }
    }
    if is_resumed {
        set_paused(&state.join(DATABASE_FILE_NAME), false)?;
    }

    Ok(true)
}
