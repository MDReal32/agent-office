use std::path::Path;

use super::constants::LOG_TAIL_LINES;

/// The last lines an office wrote to its log, which say why it ended.
pub fn read_log_tail(log_file: &Path) -> std::io::Result<String> {
    let log = std::fs::read_to_string(log_file)?;
    let lines: Vec<&str> = log.lines().collect();

    Ok(lines[lines.len().saturating_sub(LOG_TAIL_LINES)..].join("\n"))
}
