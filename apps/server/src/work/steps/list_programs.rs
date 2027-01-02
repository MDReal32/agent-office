use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::process::Command;

use super::running_program::RunningProgram;

/// The programs of this machine whose working folder can be seen.
pub async fn list_programs() -> Vec<RunningProgram> {
    if Path::new("/proc/self/cwd").exists() {
        return read_proc();
    }

    ask_lsof().await
}

fn read_proc() -> Vec<RunningProgram> {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };

    entries
        .flatten()
        .filter_map(|entry| {
            Some(RunningProgram {
                process_id: entry.file_name().to_str()?.parse().ok()?,
                parent_id: read_parent(&entry.path()),
                folder: std::fs::read_link(entry.path().join("cwd")).ok()?,
            })
        })
        .collect()
}

/// The program's name stands in brackets before its state and its parent, and may hold any character.
fn read_parent(process: &Path) -> Option<u32> {
    let stat = std::fs::read_to_string(process.join("stat")).ok()?;
    let (_, after_name) = stat.rsplit_once(')')?;

    after_name.split_whitespace().nth(1)?.parse().ok()
}

/// `lsof` answers with an error beside its list when it can't look into some program, so only the
/// list counts.
async fn ask_lsof() -> Vec<RunningProgram> {
    let output = Command::new("lsof")
        .args(["-w", "-n", "-P", "-d", "cwd", "-F", "pRn"])
        .stdin(Stdio::null())
        .output()
        .await;
    let Ok(output) = output else {
        tracing::warn!("lsof can't be run, so programs the agents left running stay");
        return Vec::new();
    };
    let (mut process_id, mut parent_id) = (None, None);
    let mut programs = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if let Some(id) = line.strip_prefix('p') {
            process_id = id.parse().ok();
            parent_id = None;
        } else if let Some(id) = line.strip_prefix('R') {
            parent_id = id.parse().ok();
        } else if let (Some(folder), Some(process_id)) = (line.strip_prefix('n'), process_id) {
            programs.push(RunningProgram {
                process_id,
                parent_id,
                folder: PathBuf::from(folder),
            });
        }
    }

    programs
}

#[cfg(test)]
mod tests {
    use super::read_parent;

    #[test]
    fn finds_the_parent_behind_a_name_with_brackets_and_spaces() {
        let process = tempfile::tempdir().unwrap();
        std::fs::write(process.path().join("stat"), "71 (a) S 9 (b) S 42 71 71 0 -1").unwrap();

        assert_eq!(read_parent(process.path()), Some(42));
    }
}
