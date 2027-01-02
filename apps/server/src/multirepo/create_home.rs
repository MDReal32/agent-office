use std::path::Path;

use super::build_new_home_config::build_new_home_config;
use super::migration_journal::MigrationJournal;
use super::multirepo_error::MultirepoError;
use super::steps::start_home_repository::start_home_repository;
use super::steps::write_home_files::write_home_files;
use crate::programs::program_runner::ProgramRunner;
use crate::workspace::constants::REPOSITORIES_DIRECTORY;
use crate::workspace::office_layout::OfficeLayout;

/// Makes an empty folder an office home without repositories.
pub async fn create_home(
    root: &Path,
    programs: &ProgramRunner,
    journal: &mut MigrationJournal,
) -> Result<OfficeLayout, MultirepoError> {
    let home = OfficeLayout::of_home(root, None);
    let name = root
        .file_name()
        .map_or_else(|| "office".to_owned(), |name| name.to_string_lossy().into_owned());
    write_home_files(&home, &build_new_home_config(&name), journal)?;
    journal.create_folder(&root.join(REPOSITORIES_DIRECTORY))?;
    start_home_repository(root, None, programs, journal).await?;

    Ok(home)
}
