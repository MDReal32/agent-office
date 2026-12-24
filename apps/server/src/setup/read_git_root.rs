use std::path::{Path, PathBuf};

use crate::programs::constants::GIT;
use crate::programs::run_program::run_program;

/// The root of the git checkout holding `directory`, or None when it isn't inside one or git isn't
/// installed.
pub async fn read_git_root(directory: &Path) -> Option<PathBuf> {
    let args = vec!["rev-parse".to_owned(), "--show-toplevel".to_owned()];

    run_program(GIT, args, directory.to_path_buf())
        .await
        .ok()
        .filter(|root| !root.is_empty())
        .map(PathBuf::from)
}
