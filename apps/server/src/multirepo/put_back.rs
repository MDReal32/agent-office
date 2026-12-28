use std::path::Path;

use super::constants::STAGING_DIRECTORY;
use super::migration_journal::MigrationJournal;
use super::multirepo_error::MultirepoError;
use crate::launch::is_office_running::is_office_running;
use crate::launch::launch_options::LaunchOptions;
use crate::launch::open_office_in_background::open_office_in_background;
use crate::settings::environment::Environment;
use crate::workspace::constants::REPOSITORIES_DIRECTORY;
use crate::workspace::office_layout::OfficeLayout;

/// Takes back all a failed migration did, and opens the office again that ran before it. Answers the
/// failure with how that went.
pub async fn put_back(
    root: &Path,
    journal: &mut MigrationJournal,
    cause: MultirepoError,
    was_running: bool,
    environment: &Environment,
) -> MultirepoError {
    let cause = Box::new(cause);
    if let Err(problem) = journal.undo_all() {
        return MultirepoError::NotPutBack {
            cause,
            problem,
            staging: journal.folder().join(STAGING_DIRECTORY),
            repository: root.join(REPOSITORIES_DIRECTORY),
        };
    }
    let old = OfficeLayout::of_workspace(root);
    let has_ended = was_running && is_office_running(&old).is_ok_and(|is_running| !is_running);
    let office = if has_ended {
        let options = LaunchOptions {
            open_browser: false,
            on_network: false,
        };
        match open_office_in_background(&old, environment, options).await {
            Ok(_) => "\nIts office runs again, in the background.".to_owned(),
            Err(error) => format!("\nIts office didn't open again: {error}"),
        }
    } else {
        String::new()
    };

    MultirepoError::PutBack { cause, office }
}
