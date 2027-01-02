use std::ffi::OsString;
use std::path::Path;

use crate::multirepo::constants::{FINDER_FILE, STAGING_DIRECTORY};
use crate::multirepo::migration_journal::MigrationJournal;
use crate::multirepo::multirepo_error::MultirepoError;
use crate::workspace::constants::{MIGRATION_DIRECTORY, REPOSITORIES_DIRECTORY};

/// Moves everything `root` holds, hidden files and `.git` included, into `repository` below it. Each
/// entry is renamed, so nothing is copied and no file's content is touched.
pub fn move_repository(root: &Path, repository: &Path, journal: &mut MigrationJournal) -> Result<(), MultirepoError> {
    let staging = journal.folder().join(STAGING_DIRECTORY);
    journal.create_folder(&staging)?;
    for entry in list_entries(root)? {
        journal.move_entry(&root.join(&entry), &staging.join(&entry))?;
    }
    let left: Vec<_> = list_entries(root)?
        .into_iter()
        .filter(|entry| entry != FINDER_FILE)
        .map(|entry| entry.to_string_lossy().into_owned())
        .collect();
    if !left.is_empty() {
        return Err(MultirepoError::Busy {
            root: root.to_path_buf(),
            left: left.join(", "),
        });
    }

    journal.create_folder(&root.join(REPOSITORIES_DIRECTORY))?;
    journal.move_entry(&staging, repository)?;

    Ok(())
}

fn list_entries(root: &Path) -> std::io::Result<Vec<OsString>> {
    let mut entries = std::fs::read_dir(root)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<std::io::Result<Vec<_>>>()?;
    entries.retain(|entry| entry != MIGRATION_DIRECTORY);
    entries.sort();

    Ok(entries)
}
