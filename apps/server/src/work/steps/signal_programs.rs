use std::process::Stdio;

use tokio::process::Command;

/// Sends the programs `signal`, such as `-TERM`.
pub async fn signal_programs(signal: &str, process_ids: &[u32]) {
    let outcome = Command::new("kill")
        .arg(signal)
        .args(process_ids.iter().map(u32::to_string))
        .stdin(Stdio::null())
        .output()
        .await;
    match outcome {
        Ok(output) if output.status.success() => {}
        Ok(output) => tracing::debug!(
            reason = %String::from_utf8_lossy(&output.stderr),
            "a program an agent left was gone already"
        ),
        Err(error) => tracing::warn!(%error, "a program an agent left can't be stopped"),
    }
}
