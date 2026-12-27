use std::cell::Cell;
use std::path::Path;

use super::begin_journal::begin_journal;
use super::check_repository::check_repository;
use super::migrate_repository::migrate_repository;
use super::migrated_office::MigratedOffice;
use super::multirepo_error::MultirepoError;
use super::put_back::put_back;
use super::wait_for_interruption::wait_for_interruption;
use crate::launch::is_office_running::is_office_running;
use crate::programs::finishing_programs::FinishingPrograms;
use crate::programs::program_runner::ProgramRunner;
use crate::settings::environment::Environment;
use crate::workspace::office_layout::OfficeLayout;

/// Migrates the repository at `root`, or leaves it as it was when a step fails or someone stops it.
/// The office that then opens in the home ends the migration, or this does when no office can.
pub async fn migrate_or_put_back(
    root: &Path,
    environment: &Environment,
    programs: &ProgramRunner,
    mut say: impl FnMut(&str) -> Result<(), MultirepoError>,
) -> Result<MigratedOffice, MultirepoError> {
    let name = check_repository(root, environment, programs).await?;
    let was_running = is_office_running(&OfficeLayout::of_workspace(root))?;
    let mut journal = begin_journal(root)?;
    let is_over = Cell::new(false);
    let programs = FinishingPrograms::new(programs);
    let migrated = tokio::select! {
        biased;
        () = wait_for_interruption(&is_over) => Err(MultirepoError::Interrupted),
        migrated = migrate_repository(root, &name, environment, &programs.runner, &mut journal, &mut say) => migrated,
    };
    programs.finished().await;
    let migrated = match migrated {
        Ok((home, false)) => journal.commit().map(|()| (home, false)).map_err(MultirepoError::from),
        migrated => migrated,
    };

    match migrated {
        Ok((home, can_start)) => Ok(MigratedOffice {
            home,
            journal,
            was_running,
            can_start,
        }),
        Err(cause) => Err(put_back(root, &mut journal, cause, was_running, environment).await),
    }
}
