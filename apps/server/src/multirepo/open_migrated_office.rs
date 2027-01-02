use std::cell::Cell;

use super::migrated_office::MigratedOffice;
use super::multirepo_error::MultirepoError;
use super::put_back::put_back;
use super::wait_for_interruption::wait_for_interruption;
use crate::launch::launch_error::LaunchError;
use crate::launch::launch_options::LaunchOptions;
use crate::launch::open_office::open_office;
use crate::settings::environment::Environment;

/// Runs the office of a home that a repository just moved into. The migration is over once the office
/// can open; when it can't, everything goes back.
pub async fn open_migrated_office(
    migrated: MigratedOffice,
    environment: &Environment,
    options: LaunchOptions,
) -> Result<(), MultirepoError> {
    let MigratedOffice {
        home,
        mut journal,
        was_running,
        ..
    } = migrated;
    let is_over = Cell::new(false);
    let once_ready = || {
        journal.commit().map_err(LaunchError::RunDirectory)?;
        is_over.set(true);
        Ok(())
    };
    let ran = tokio::select! {
        biased;
        () = wait_for_interruption(&is_over) => Err(MultirepoError::Interrupted),
        ran = open_office(&home, environment, options, once_ready) => ran.map_err(MultirepoError::from),
    };

    match ran {
        Err(MultirepoError::Interrupted) if is_over.get() => Ok(()),
        Err(cause) if !is_over.get() => Err(put_back(&home.root, &mut journal, cause, was_running, environment).await),
        ran => ran,
    }
}
