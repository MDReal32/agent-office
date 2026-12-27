use std::path::{Path, PathBuf};

use super::checkout_state::CheckoutState;
use super::constants::PREVIEW_DIRECTORY;
use super::copy_database::copy_database;
use super::find_remote_url::find_remote_url;
use super::list_worktrees::list_worktrees;
use super::migration_journal::MigrationJournal;
use super::multirepo_error::MultirepoError;
use super::steps::copy_claude_sessions::copy_claude_sessions;
use super::steps::move_database::move_database;
use super::steps::move_repository::move_repository;
use super::steps::repair_worktrees::repair_worktrees;
use super::steps::save_and_stop_office::save_and_stop_office;
use super::steps::start_home_repository::start_home_repository;
use super::steps::write_home_files::write_home_files;
use crate::database::constants::DATABASE_FILE_NAME;
use crate::launch::check_setup_finished::check_setup_finished;
use crate::launch::is_office_running::is_office_running;
use crate::launch::launch_error::LaunchError;
use crate::programs::program_runner::ProgramRunner;
use crate::settings::environment::Environment;
use crate::setup::constants::STARTING_OFFICE_CONFIG;
use crate::workspace::constants::REPOSITORIES_DIRECTORY;
use crate::workspace::load_office_config::load_office_config;
use crate::workspace::office_layout::OfficeLayout;

/// Moves the repository at `root` into an office home at the same place, as `repos/<name>`. Each
/// change is in the journal first, so whoever called takes all of it back when this fails or is
/// dropped halfway. Answers the home, and whether its office can be started: it can't when setup was
/// never done.
pub async fn migrate_repository(
    root: &Path,
    name: &str,
    environment: &Environment,
    programs: &ProgramRunner,
    journal: &mut MigrationJournal,
    say: &mut impl FnMut(&str) -> Result<(), MultirepoError>,
) -> Result<(OfficeLayout, bool), MultirepoError> {
    let old = OfficeLayout::of_workspace(root);
    let was_running = is_office_running(&old)?;
    let mut is_resumed = false;
    if was_running {
        say("Pausing the agents, who write down where they are")?;
        is_resumed = save_and_stop_office(&old, journal).await?;
    }
    let can_start = was_running || is_set_up(&old, environment, journal)?;

    let worktrees = list_worktrees(programs, root).await?;
    let mut before = Vec::new();
    for checkout in std::iter::once(root).chain(worktrees.iter().map(PathBuf::as_path)) {
        before.push(CheckoutState::read(programs, checkout).await?);
    }
    let config = match std::fs::read_to_string(&old.config_file) {
        Ok(config) => config,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => STARTING_OFFICE_CONFIG.to_owned(),
        Err(error) => return Err(error.into()),
    };

    let path = format!("{REPOSITORIES_DIRECTORY}/{name}");
    say(&format!("Moving everything into {path}"))?;
    let home = OfficeLayout::of_home(root, Some(&path));
    let repository = &home.workspace_root;
    move_repository(root, repository, journal)?;
    write_home_files(&home, Some(name), &config, journal)?;
    check_home_config(&home)?;
    let state = home.database_file.parent().unwrap_or(root);
    if move_database(repository, state, is_resumed, journal)? {
        say("Moved the queue, chats and ideas into .state")?;
        copy_claude_sessions(&home.database_file, root, repository, environment, journal)?;
    }

    let moved_worktrees: Vec<PathBuf> = worktrees
        .iter()
        .map(|worktree| {
            worktree
                .strip_prefix(root)
                .map_or_else(|_| worktree.clone(), |inside| repository.join(inside))
        })
        .collect();
    repair_worktrees(repository, &moved_worktrees, programs, journal).await?;
    let checkouts = std::iter::once(repository).chain(&moved_worktrees);
    for (checkout, before) in checkouts.zip(&before) {
        let after = CheckoutState::read(programs, checkout).await?;
        if after != *before {
            return Err(MultirepoError::Different {
                checkout: checkout.clone(),
                difference: before.difference(&after),
            });
        }
    }

    let url = find_remote_url(programs, repository).await?;
    let submodule = url
        .as_deref()
        .filter(|_| before.first().is_some_and(CheckoutState::has_commit))
        .map(|url| (name, url));
    start_home_repository(root, submodule, programs, journal).await?;
    say(match submodule {
        Some(_) => "Added the project to the home as a submodule",
        None => "The project has no remote or no commit yet, so it becomes a submodule at a later start",
    })?;

    Ok((home, can_start))
}

/// The home's agents must work by the very settings the repository had.
fn check_home_config(home: &OfficeLayout) -> Result<(), MultirepoError> {
    let mut read = load_office_config(&home.config_file)?;
    let main = read.multirepo.take().and_then(|multirepo| multirepo.main);
    let own = OfficeLayout::of_workspace(&home.workspace_root).config_file;
    let is_same = !own.exists() || load_office_config(&own)? == read;
    if !is_same || main.map(|main| home.root.join(main)).as_ref() != Some(&home.workspace_root) {
        return Err(MultirepoError::ConfigChanged);
    }

    Ok(())
}

/// Looks into a copy of the database: opening the original could already change it.
fn is_set_up(
    old: &OfficeLayout,
    environment: &Environment,
    journal: &mut MigrationJournal,
) -> Result<bool, MultirepoError> {
    let preview = journal.folder().join(PREVIEW_DIRECTORY);
    std::fs::create_dir_all(&preview)?;
    copy_database(&old.root, &preview)?;
    let copied = OfficeLayout {
        database_file: preview.join(DATABASE_FILE_NAME),
        ..old.clone()
    };

    match check_setup_finished(&copied, environment) {
        Ok(()) => Ok(true),
        Err(LaunchError::SetupUnfinished(_)) => Ok(false),
        Err(_) if !old.config_file.exists() => Ok(false),
        Err(error) => Err(error.into()),
    }
}
