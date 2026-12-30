use std::path::Path;
use std::process::Stdio;

use tokio::process::Command;
use tokio::time::{Instant, sleep};

use super::constants::{TRIAL, TRIAL_POLL};
use crate::launch::is_office_running::is_office_running;
use crate::launch::launch_error::LaunchError;
use crate::workspace::office_layout::OfficeLayout;

/// Opens the office with this executable in the background, and watches that it stays open for a
/// moment.
pub async fn open_version(executable: &Path, layout: &OfficeLayout, on_network: bool) -> Result<(), LaunchError> {
    let started = Command::new(executable)
        .args(["start", "--no-open"])
        .args(on_network.then_some("--host"))
        .current_dir(&layout.root)
        .stdin(Stdio::null())
        .output()
        .await
        .map_err(LaunchError::Background)?;
    let printed = String::from_utf8_lossy(&started.stderr).trim().to_owned();
    if !started.status.success() {
        return Err(LaunchError::NeverOpened { printed });
    }

    let end = Instant::now() + TRIAL;
    while Instant::now() < end {
        if !is_office_running(layout).map_err(LaunchError::RunDirectory)? {
            return Err(LaunchError::NeverOpened {
                printed: "it ended right after it had opened".to_owned(),
            });
        }
        sleep(TRIAL_POLL).await;
    }

    Ok(())
}
