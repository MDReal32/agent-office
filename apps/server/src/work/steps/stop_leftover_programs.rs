use std::path::Path;

use super::constants::PROGRAM_STOP_GRACE;
use super::find_leftover_programs_in::find_leftover_programs_in;
use super::signal_programs::signal_programs;

/// Ends the programs a step left running in its folder, such as a server its agent started: they
/// outlive Claude Code. What the office itself has running there stays.
pub async fn stop_leftover_programs(folder: &Path) {
    let programs = find_leftover_programs_in(folder).await;
    if programs.is_empty() {
        return;
    }
    signal_programs("-TERM", &programs).await;
    tokio::time::sleep(PROGRAM_STOP_GRACE).await;
    let stubborn = find_leftover_programs_in(folder).await;
    if !stubborn.is_empty() {
        signal_programs("-KILL", &stubborn).await;
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::path::Path;
    use std::process::Stdio;

    use tokio::process::Command;

    use super::stop_leftover_programs;

    /// A program whose starter has ended, as an agent's has.
    async fn leave(folder: &Path) -> String {
        let left = Command::new("sh")
            .args(["-c", "sleep 60 > /dev/null 2>&1 & echo $!"])
            .current_dir(folder)
            .output()
            .await
            .unwrap();

        String::from_utf8(left.stdout).unwrap().trim().to_owned()
    }

    async fn is_running(process_id: &str) -> bool {
        let asked = Command::new("kill")
            .args(["-0", process_id])
            .stderr(Stdio::null())
            .status()
            .await;

        asked.unwrap().success()
    }

    #[tokio::test]
    async fn stops_what_was_left_in_the_folder_and_nothing_else() {
        let folder = tempfile::tempdir().unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        std::fs::create_dir(folder.path().join("app")).unwrap();
        let left = leave(&folder.path().join("app")).await;
        let other = leave(elsewhere.path()).await;
        assert!(is_running(&left).await);

        stop_leftover_programs(folder.path()).await;

        assert!(!is_running(&left).await);
        assert!(is_running(&other).await);
        Command::new("kill").arg(&other).status().await.unwrap();
    }

    #[tokio::test]
    async fn lets_what_the_office_runs_there_go_on() {
        let folder = tempfile::tempdir().unwrap();
        let mut answer = Command::new("sh")
            .args(["-c", "cat; exit 7"])
            .current_dir(folder.path())
            .stdin(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .unwrap();

        stop_leftover_programs(folder.path()).await;

        assert!(answer.try_wait().unwrap().is_none());
        drop(answer.stdin.take());
        assert_eq!(answer.wait().await.unwrap().code(), Some(7));
    }
}
