use std::cell::Cell;
use std::path::Path;

use super::begin_journal::begin_journal;
use super::create_home::create_home;
use super::multirepo_error::MultirepoError;
use super::put_back::put_back;
use super::wait_for_interruption::wait_for_interruption;
use crate::programs::finishing_programs::FinishingPrograms;
use crate::programs::program_runner::ProgramRunner;
use crate::settings::environment::Environment;
use crate::workspace::office_layout::OfficeLayout;

/// Makes the empty folder at `root` an office home, or leaves it empty when a step fails.
pub async fn create_home_or_put_back(
    root: &Path,
    environment: &Environment,
    programs: &ProgramRunner,
) -> Result<OfficeLayout, MultirepoError> {
    let mut journal = begin_journal(root)?;
    let is_over = Cell::new(false);
    let programs = FinishingPrograms::new(programs);
    let created = tokio::select! {
        biased;
        () = wait_for_interruption(&is_over) => Err(MultirepoError::Interrupted),
        created = create_home(root, &programs.runner, &mut journal) => created,
    };
    programs.finished().await;
    let committed = match created {
        Ok(home) => journal.commit().map(|()| home).map_err(MultirepoError::from),
        Err(error) => Err(error),
    };

    match committed {
        Ok(home) => Ok(home),
        Err(cause) => Err(put_back(root, &mut journal, cause, false, environment).await),
    }
}
