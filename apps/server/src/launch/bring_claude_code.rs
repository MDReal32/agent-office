use std::io::{IsTerminal, Write, stderr};
use std::path::PathBuf;

use crate::claude::claude_download_error::ClaudeDownloadError;
use crate::claude::constants::{CLAUDE_CODE_RELEASES_URL, CLAUDE_CODE_VERSION};
use crate::claude::ensure_claude_code::ensure_claude_code;

const BYTES_IN_MEGABYTE: u64 = 1_000_000;

/// The Claude Code the office runs its agents with. The first office on a machine downloads it, and
/// says so with how far it is, since that takes a while.
pub async fn bring_claude_code() -> Result<PathBuf, ClaudeDownloadError> {
    let home = std::env::home_dir().ok_or(ClaudeDownloadError::NoHome)?;
    let is_terminal = stderr().is_terminal();
    let mut shown = None;

    let executable = ensure_claude_code(&home, CLAUDE_CODE_RELEASES_URL, |received, size| {
        let percent = received * 100 / size.max(1);
        if shown == Some(percent) || (shown.is_some() && !is_terminal) {
            return;
        }
        shown = Some(percent);
        let start = if is_terminal { "\r" } else { "" };
        let end = if is_terminal { "" } else { "\n" };
        write!(
            stderr(),
            "{start}Downloading Claude Code {CLAUDE_CODE_VERSION}, {} MB: {percent}%{end}",
            size / BYTES_IN_MEGABYTE
        )
        .ok();
    })
    .await;
    if shown.is_some() && is_terminal {
        eprintln!();
    }

    executable
}
