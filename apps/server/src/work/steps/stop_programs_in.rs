use std::path::Path;

use super::constants::PROGRAM_STOP_GRACE;
use super::find_programs_in::find_programs_in;
use super::signal_programs::signal_programs;

/// Ends every program in `folder`, whoever started it, before the folder is used anew or removed.
pub async fn stop_programs_in(folder: &Path) {
    let programs = find_programs_in(folder).await;
    if programs.is_empty() {
        return;
    }
    signal_programs("-TERM", &programs).await;
    tokio::time::sleep(PROGRAM_STOP_GRACE).await;
    let stubborn = find_programs_in(folder).await;
    if !stubborn.is_empty() {
        signal_programs("-KILL", &stubborn).await;
    }
}

#[cfg(all(test, unix))]
mod tests {
    use tokio::process::Command;

    use super::stop_programs_in;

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

        stop_programs_in(folder.path()).await;

        assert!(left.wait().await.is_ok_and(|status| !status.success()));
        assert!(other.try_wait().unwrap().is_none());
    }
}
