use crate::multirepo::constants::{
    GITIGNORE_FILE, HOME_GITIGNORE, HOME_PROJECTS_RULE, HOME_PROJECTS_RULE_FILE, HOME_RULES_DIRECTORIES,
};
use crate::multirepo::migration_journal::MigrationJournal;
use crate::multirepo::multirepo_error::MultirepoError;
use crate::workspace::constants::HOME_STATE_DIRECTORY;
use crate::workspace::office_layout::OfficeLayout;

/// Writes what makes a folder an office home: its `office.yml`, which says `config`, its `.gitignore`, the
/// rule on its repositories' own rules and its folder for what git doesn't keep.
pub fn write_home_files(
    layout: &OfficeLayout,
    config: &str,
    journal: &mut MigrationJournal,
) -> Result<(), MultirepoError> {
    journal.create_file(&layout.config_file, config)?;
    journal.create_file(&layout.root.join(GITIGNORE_FILE), HOME_GITIGNORE)?;
    for folder in HOME_RULES_DIRECTORIES {
        journal.create_folder(&layout.root.join(folder))?;
    }
    journal.create_file(&layout.root.join(HOME_PROJECTS_RULE_FILE), HOME_PROJECTS_RULE)?;
    let state = layout.root.join(HOME_STATE_DIRECTORY);
    journal.expect_tree(&state)?;
    std::fs::create_dir(state)?;

    Ok(())
}
