use std::io::ErrorKind;
use std::path::Path;

use super::migration_journal::MigrationJournal;
use super::multirepo_error::MultirepoError;

pub fn begin_journal(root: &Path) -> Result<MigrationJournal, MultirepoError> {
    MigrationJournal::begin(root).map_err(|error| {
        if error.kind() == ErrorKind::AlreadyExists {
            MultirepoError::Running(root.to_path_buf())
        } else {
            error.into()
        }
    })
}
