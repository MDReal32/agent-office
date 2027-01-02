use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::ChildStderr;

pub async fn log_claude_errors(stderr: ChildStderr) {
    let mut lines = BufReader::new(stderr).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        tracing::warn!(line, "Claude Code");
    }
}
