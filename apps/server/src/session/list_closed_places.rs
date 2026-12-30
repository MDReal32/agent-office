use std::path::{Path, PathBuf};

use crate::workspace::constants::{HOME_STATE_DIRECTORY, REPOSITORIES_DIRECTORY};

/// What whoever works in one repository of a home may not read: the other repositories, and what the office keeps
/// for itself.
pub fn list_closed_places(home: &Path, repository: &str) -> Vec<PathBuf> {
    let own = home.join(REPOSITORIES_DIRECTORY).join(repository);
    let folders = std::fs::read_dir(home.join(REPOSITORIES_DIRECTORY))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|folder| *folder != own);

    folders.chain([home.join(HOME_STATE_DIRECTORY)]).collect()
}
