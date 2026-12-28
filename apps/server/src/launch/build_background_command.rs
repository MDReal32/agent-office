use std::fs::File;
use std::path::Path;
use std::process::{Command, Stdio};

use super::launch_options::LaunchOptions;

/// This executable as an office of its own: out of the terminal's process group, so closing the
/// terminal or Ctrl+C there leaves it running, and writing to `log` instead of the terminal.
pub fn build_background_command(workspace_root: &Path, log: File, options: LaunchOptions) -> std::io::Result<Command> {
    let mut command = Command::new(std::env::current_exe()?);
    command
        .arg("--no-open")
        .args(options.on_network.then_some("--host"))
        .current_dir(workspace_root)
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);

    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(windows)]
    {
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        std::os::windows::process::CommandExt::creation_flags(
            &mut command,
            DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP,
        );
    }

    Ok(command)
}
