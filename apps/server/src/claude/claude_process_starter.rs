use std::path::PathBuf;
use std::sync::Arc;

use super::claude_starter::ClaudeStarter;
use super::start_claude_process::start_claude_process;

/// Starts each session as a Claude Code process of `executable`.
pub fn claude_process_starter(executable: PathBuf) -> ClaudeStarter {
    let executable = Arc::new(executable);

    ClaudeStarter::new(move |options, host| {
        let executable = executable.clone();
        Box::pin(async move { start_claude_process(&executable, options, host).await })
    })
}
