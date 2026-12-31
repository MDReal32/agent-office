use tokio::time::{Instant, sleep};

use super::bring_claude_code::bring_claude_code;
use super::build_background_command::build_background_command;
use super::check_setup_finished::check_setup_finished;
use super::constants::{LAUNCH_POLL, LOG_FILE_NAME, START_TIMEOUT};
use super::create_run_directory::create_run_directory;
use super::describe_addresses::describe_addresses;
use super::find_network_urls::find_network_urls;
use super::launch_error::LaunchError;
use super::launch_options::LaunchOptions;
use super::office_lock::OfficeLock;
use super::open_in_browser::open_in_browser;
use super::open_log_file::open_log_file;
use super::read_log_tail::read_log_tail;
use super::read_office_process_id::read_office_process_id;
use super::read_workspace_settings::read_workspace_settings;
use crate::settings::environment::Environment;
use crate::settings::resolve_office_settings::resolve_office_settings;
use crate::workspace::office_layout::OfficeLayout;

/// Starts an office as a process of its own, waits until it is open and leaves
/// it running, so neither a terminal nor the package manager that ran the script stays behind for it.
/// An office that already runs is only opened. Answers what to tell the person.
pub async fn open_office_in_background(
    layout: &OfficeLayout,
    environment: &Environment,
    options: LaunchOptions,
) -> Result<String, LaunchError> {
    check_setup_finished(layout, environment)?;
    let office_url = resolve_office_settings(&read_workspace_settings(&layout.database_file)?, environment)?.office_url;

    let home = std::env::home_dir().ok_or(LaunchError::NoHome)?;
    let Some(lock) = OfficeLock::take(layout, &home).map_err(LaunchError::RunDirectory)? else {
        if options.open_browser {
            open_in_browser(&office_url);
        }
        let host_hint = if options.on_network {
            ". To open it to the local network, stop it with `agent-office stop` and start it again with --host"
        } else {
            ""
        };
        return Ok(format!("The office is already open at {office_url}{host_hint}"));
    };
    bring_claude_code().await?;
    create_run_directory(&layout.run_directory).map_err(LaunchError::RunDirectory)?;
    let log_file = layout.run_directory.join(LOG_FILE_NAME);
    let (log, log_start) = open_log_file(&log_file).map_err(LaunchError::RunDirectory)?;
    drop(lock);
    let mut office = build_background_command(&layout.root, log, options)
        .and_then(|mut command| command.spawn())
        .map_err(LaunchError::Background)?;

    let deadline = Instant::now() + START_TIMEOUT;
    while read_office_process_id(&layout.run_directory) != Some(office.id()) {
        let ended = office.try_wait().map_err(LaunchError::Background)?.is_some();
        if ended || Instant::now() > deadline {
            if !ended {
                office.kill().map_err(LaunchError::Background)?;
            }
            return Err(LaunchError::NeverOpened {
                printed: read_log_tail(&log_file, log_start).map_err(LaunchError::RunDirectory)?,
            });
        }
        sleep(LAUNCH_POLL).await;
    }

    if options.open_browser {
        open_in_browser(&office_url);
    }
    Ok(format!(
        "The office is open.\n\n{}\n\nIt runs in the background: stop it with `agent-office stop`. Its log is {}",
        describe_addresses(&office_url, &find_network_urls(&office_url, options)?, options),
        log_file.display()
    ))
}
