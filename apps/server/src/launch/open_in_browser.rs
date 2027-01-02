use std::process::{Command, Stdio};

use super::find_browser_command::find_browser_command;

/// Opens the office in the default browser without waiting for it. A machine with no browser only
/// logs a warning, since the office runs either way.
pub fn open_in_browser(url: &str) {
    let opener = find_browser_command(std::env::consts::OS, url);
    let spawned = Command::new(opener.command)
        .args(&opener.args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Err(error) = spawned {
        tracing::warn!(url, %error, "couldn't open the office in a browser");
    }
}
