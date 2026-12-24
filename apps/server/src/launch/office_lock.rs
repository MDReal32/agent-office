use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};

use super::constants::{LOCK_FILE_NAME, PROCESS_ID_FILE_NAME};
use super::create_run_directory::create_run_directory;

/// Held by the one office that runs in a workspace, for as long as its process lives: the system
/// releases it however the process ends. Two offices over one database would both answer its people.
/// The process id sits in a file of its own, since Windows lets nobody read a locked one.
#[derive(Debug)]
pub struct OfficeLock {
    _file: File,
    process_id_file: PathBuf,
}

impl OfficeLock {
    /// Takes the workspace's lock, or answers `None` when an office already runs there.
    pub fn take(workspace_root: &Path) -> std::io::Result<Option<Self>> {
        let directory = create_run_directory(workspace_root)?;
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(directory.join(LOCK_FILE_NAME))?;
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Ok(None),
            Err(TryLockError::Error(error)) => return Err(error),
        }
        let process_id_file = directory.join(PROCESS_ID_FILE_NAME);
        if process_id_file.exists() {
            std::fs::remove_file(&process_id_file)?;
        }

        Ok(Some(Self {
            _file: file,
            process_id_file,
        }))
    }

    /// Writes down which process the office is, which says it is open.
    pub fn announce(&self) -> std::io::Result<()> {
        std::fs::write(&self.process_id_file, std::process::id().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::OfficeLock;
    use crate::launch::read_office_process_id::read_office_process_id;

    #[test]
    fn lets_one_office_run_in_a_workspace_and_the_next_one_after_it_ended() {
        let workspace = tempfile::tempdir().unwrap();
        let first = OfficeLock::take(workspace.path()).unwrap().unwrap();
        first.announce().unwrap();

        assert!(OfficeLock::take(workspace.path()).unwrap().is_none());
        assert_eq!(read_office_process_id(workspace.path()), Some(std::process::id()));

        drop(first);

        assert!(OfficeLock::take(workspace.path()).unwrap().is_some());
        assert_eq!(read_office_process_id(workspace.path()), None);
    }

    #[test]
    fn keeps_its_files_out_of_git() {
        let workspace = tempfile::tempdir().unwrap();

        let _lock = OfficeLock::take(workspace.path()).unwrap();

        let gitignore = workspace.path().join(".claude/office/run/.gitignore");
        assert_eq!(std::fs::read_to_string(gitignore).unwrap(), "*\n");
    }
}
