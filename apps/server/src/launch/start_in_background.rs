use std::fs::File;

use tokio::time::{Instant, sleep};

use super::bring_claude_code::bring_claude_code;
use super::build_background_command::build_background_command;
use super::check_setup_finished::check_setup_finished;
use super::constants::{LAUNCH_POLL, LOG_FILE_NAME, START_TIMEOUT};
use super::create_run_directory::create_run_directory;
use super::launch_error::LaunchError;
use super::office_lock::OfficeLock;
use super::open_in_browser::open_in_browser;
use super::read_log_tail::read_log_tail;
use super::read_office_process_id::read_office_process_id;
use super::read_workspace_settings::read_workspace_settings;
use crate::settings::read_environment::read_environment;
use crate::settings::resolve_office_settings::resolve_office_settings;
use crate::workspace::find_workspace_root::find_workspace_root;

/// `agent-office start`: starts the office as a process of its own, waits until it is open and leaves
/// it running, so neither a terminal nor the package manager that ran the script stays behind for it.
/// An office that already runs in the workspace is only opened. Answers what to tell the person.
pub async fn start_in_background(open_browser: bool) -> Result<String, LaunchError> {
    let environment = read_environment();
    let current_directory = std::env::current_dir().map_err(LaunchError::CurrentDirectory)?;
    let workspace_root = find_workspace_root(&current_directory)?;
    check_setup_finished(&workspace_root, &environment)?;
    let office_url = resolve_office_settings(&read_workspace_settings(&workspace_root)?, &environment)?.office_url;

    let home = std::env::home_dir().ok_or(LaunchError::NoHome)?;
    let Some(lock) = OfficeLock::take(&workspace_root, &home).map_err(LaunchError::RunDirectory)? else {
        if open_browser {
            open_in_browser(&office_url);
        }
        return Ok(format!("The office is already open at {office_url}"));
    };
    bring_claude_code().await?;
    let log_file = create_run_directory(&workspace_root)
        .map_err(LaunchError::RunDirectory)?
        .join(LOG_FILE_NAME);
    let log = File::create(&log_file).map_err(LaunchError::RunDirectory)?;
    drop(lock);
    let mut office = build_background_command(&workspace_root, log)
        .and_then(|mut command| command.spawn())
        .map_err(LaunchError::Background)?;

    let deadline = Instant::now() + START_TIMEOUT;
    while read_office_process_id(&workspace_root) != Some(office.id()) {
        let ended = office.try_wait().map_err(LaunchError::Background)?.is_some();
        if ended || Instant::now() > deadline {
            if !ended {
                office.kill().map_err(LaunchError::Background)?;
            }
            return Err(LaunchError::NeverOpened {
                printed: read_log_tail(&log_file).map_err(LaunchError::RunDirectory)?,
            });
        }
        sleep(LAUNCH_POLL).await;
    }

    if open_browser {
        open_in_browser(&office_url);
    }
    Ok(format!(
        "The office is open at {office_url}\nIt runs in the background: stop it with `agent-office stop`. Its log is {}",
        log_file.display()
    ))
}
