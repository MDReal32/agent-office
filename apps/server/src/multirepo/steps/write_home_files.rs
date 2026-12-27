use crate::multirepo::build_home_config::build_home_config;
use crate::multirepo::constants::{GITIGNORE_FILE, HOME_GITIGNORE};
use crate::multirepo::migration_journal::MigrationJournal;
use crate::multirepo::multirepo_error::MultirepoError;
use crate::workspace::constants::HOME_STATE_DIRECTORY;
use crate::workspace::office_layout::OfficeLayout;

/// Writes what makes a folder an office home: its `office.yml` from `config`, its `.gitignore` and its
/// folder for what git doesn't keep.
pub fn write_home_files(
    layout: &OfficeLayout,
    repository_name: Option<&str>,
    config: &str,
    journal: &mut MigrationJournal,
) -> Result<(), MultirepoError> {
    journal.create_file(&layout.config_file, &build_home_config(repository_name, config))?;
    journal.create_file(&layout.root.join(GITIGNORE_FILE), HOME_GITIGNORE)?;
    let state = layout.root.join(HOME_STATE_DIRECTORY);
    journal.expect_tree(&state)?;
    std::fs::create_dir(state)?;

    Ok(())
}
