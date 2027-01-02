use std::path::Path;

use super::constants::LOG_TAIL_LINES;

/// The last lines an office wrote to its log from the place `start` on, which say why it ended.
pub fn read_log_tail(log_file: &Path, start: u64) -> std::io::Result<String> {
    let log = std::fs::read(log_file)?;
    let start = usize::try_from(start).unwrap_or(usize::MAX).min(log.len());
    let written = String::from_utf8_lossy(&log[start..]);
    let lines: Vec<&str> = written.lines().collect();

    Ok(lines[lines.len().saturating_sub(LOG_TAIL_LINES)..].join("\n"))
}
