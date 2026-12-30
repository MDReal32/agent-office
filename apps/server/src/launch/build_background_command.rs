use std::fs::File;
use std::path::Path;
use std::process::{Command, Stdio};

use super::detach_program::detach_program;
use super::launch_options::LaunchOptions;

/// This executable as an office of its own, which outlives the terminal and writes to `log` instead of
/// it.
pub fn build_background_command(workspace_root: &Path, log: File, options: LaunchOptions) -> std::io::Result<Command> {
    let mut command = Command::new(std::env::current_exe()?);
    command
        .arg("--no-open")
        .args(options.on_network.then_some("--host"))
        .current_dir(workspace_root)
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    detach_program(&mut command);

    Ok(command)
}
