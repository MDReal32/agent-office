use std::path::Path;
use std::process::Stdio;

use tokio::process::Command;

use super::constants::PROGRAM_STOP_GRACE;
use super::find_programs_in::find_programs_in;

/// Ends the programs a step left running in its folder, such as a server its agent started: they
/// outlive Claude Code.
pub async fn stop_leftover_programs(folder: &Path) {
    let programs = find_programs_in(folder).await;
    if programs.is_empty() {
        return;
    }
    signal("-TERM", &programs).await;
    tokio::time::sleep(PROGRAM_STOP_GRACE).await;
    let stubborn = find_programs_in(folder).await;
    if !stubborn.is_empty() {
        signal("-KILL", &stubborn).await;
    }
}

async fn signal(signal: &str, process_ids: &[u32]) {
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

#[cfg(all(test, unix))]
mod tests {
    use tokio::process::Command;

    use super::stop_leftover_programs;

    #[tokio::test]
    async fn stops_what_runs_in_the_folder_and_nothing_else() {
        let folder = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        let start = |directory: &std::path::Path| {
            Command::new("sleep")
                .arg("60")
                .current_dir(directory)
                .kill_on_drop(true)
                .spawn()
                .unwrap()
        };
        std::fs::create_dir(folder.path().join("app")).unwrap();
        let mut left = start(&folder.path().join("app"));
        let mut other = start(elsewhere.path());

        stop_leftover_programs(folder.path()).await;

        assert!(left.wait().await.is_ok_and(|status| !status.success()));
        assert!(other.try_wait().unwrap().is_none());
    }
}
