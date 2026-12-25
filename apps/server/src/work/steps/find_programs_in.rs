use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::process::Command;

/// The process ids of the programs whose working folder is `folder` or inside it, the office's own
/// left out.
pub async fn find_programs_in(folder: &Path) -> Vec<u32> {
    let folder = folder.canonicalize().unwrap_or_else(|_| folder.to_path_buf());
    let programs = if Path::new("/proc/self/cwd").exists() {
        read_proc()
    } else {
        ask_lsof().await
    };

    programs
        .into_iter()
        .filter(|(process_id, directory)| *process_id != std::process::id() && directory.starts_with(&folder))
        .map(|(process_id, _)| process_id)
        .collect()
}

fn read_proc() -> Vec<(u32, PathBuf)> {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };

    entries
        .flatten()
        .filter_map(|entry| {
            let process_id = entry.file_name().to_str()?.parse().ok()?;
            Some((process_id, std::fs::read_link(entry.path().join("cwd")).ok()?))
        })
        .collect()
}

/// `lsof` answers with an error beside its list when it can't look into some program, so only the
/// list counts.
async fn ask_lsof() -> Vec<(u32, PathBuf)> {
    let output = Command::new("lsof")
        .args(["-w", "-n", "-P", "-d", "cwd", "-F", "pn"])
        .stdin(Stdio::null())
        .output()
        .await;
    let Ok(output) = output else {
        tracing::warn!("lsof can't be run, so programs the agents left running stay");
        return Vec::new();
    };
    let mut process_id = None;
    let mut programs = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if let Some(id) = line.strip_prefix('p') {
            process_id = id.parse().ok();
        } else if let (Some(directory), Some(id)) = (line.strip_prefix('n'), process_id) {
            programs.push((id, PathBuf::from(directory)));
        }
    }

    programs
}
