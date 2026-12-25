use std::process::Stdio;

use tokio::process::Command;
use tokio::time::{Instant, sleep};

use super::constants::{LAUNCH_POLL, STOP_TIMEOUT};
use super::find_stop_command::find_stop_command;
use super::launch_error::LaunchError;
use super::office_lock::OfficeLock;
use super::read_office_process_id::read_office_process_id;
use crate::workspace::find_workspace_root::find_workspace_root;

/// `agent-office stop`: ends the office that runs in the workspace and waits until it has. A free
/// lock means none runs, so the process id an office left behind when it crashed, which another
/// program may have by now, is never used. Answers what to tell the person.
pub async fn stop_office() -> Result<String, LaunchError> {
    let current_directory = std::env::current_dir().map_err(LaunchError::CurrentDirectory)?;
    let workspace_root = find_workspace_root(&current_directory)?;
    let home = std::env::home_dir().ok_or(LaunchError::NoHome)?;
    let is_running = || {
        OfficeLock::take(&workspace_root, &home)
            .map(|lock| lock.is_none())
            .map_err(LaunchError::RunDirectory)
    };
    if !is_running()? {
        return Ok("No office is running in this workspace.".to_owned());
    }

    let process_id = read_office_process_id(&workspace_root).ok_or(LaunchError::StillStarting)?;
    let stopper = find_stop_command(std::env::consts::OS, process_id);
    Command::new(stopper.command)
        .args(&stopper.args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .await
        .map_err(LaunchError::Background)?;

    let deadline = Instant::now() + STOP_TIMEOUT;
    while is_running()? {
        if Instant::now() > deadline {
            return Err(LaunchError::NeverStopped { process_id });
        }
        sleep(LAUNCH_POLL).await;
    }

    Ok("The office stopped.".to_owned())
}
