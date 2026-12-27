use std::path::{Path, PathBuf};

use super::constants::STAGING_DIRECTORY;
use super::migration_journal::MigrationJournal;
use super::multirepo_error::MultirepoError;
use crate::workspace::constants::{MIGRATION_DIRECTORY, REPOSITORIES_DIRECTORY};

/// Takes back a migration at or above `directory` that was cut short, as by the process being killed.
/// Answers the folder it put right, or `None` when there was nothing to take back.
pub fn put_back_unfinished(directory: &Path) -> Result<Option<PathBuf>, MultirepoError> {
    let Some(root) = directory
        .ancestors()
        .find(|folder| folder.join(MIGRATION_DIRECTORY).is_dir())
    else {
        return Ok(None);
    };
    let mut journal = MigrationJournal::open(root)?.ok_or_else(|| MultirepoError::Running(root.to_path_buf()))?;
    let is_put_back = journal.has_changes();
    journal.undo_all().map_err(|problem| MultirepoError::NotPutBack {
        cause: Box::new(MultirepoError::CutShort),
        problem,
        staging: journal.folder().join(STAGING_DIRECTORY),
        repository: root.join(REPOSITORIES_DIRECTORY),
    })?;

    Ok(is_put_back.then(|| root.to_path_buf()))
}
