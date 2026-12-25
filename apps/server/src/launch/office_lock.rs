use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};

use super::clear_announcement::clear_announcement;
use super::constants::{
    LOCK_FILE_NAME, OFFICE_NAME_BYTES, OFFICE_NAME_FILE_NAME, OFFICES_DIRECTORY, PROCESS_ID_FILE_NAME,
};
use super::create_run_directory::create_run_directory;
use super::write_private_file::write_private_file;
use crate::access::hook_key::HookKey;
use crate::auth::generate_secret::generate_secret;
use crate::constants::OFFICE_HOME_DIRECTORY;

/// Held by the one office that runs in a workspace, for as long as its process lives: the system
/// releases it however the process ends. Two offices over one database would both answer its people.
/// The process id sits in a file of its own, since Windows lets nobody read a locked one.
#[derive(Debug)]
pub struct OfficeLock {
    file: File,
    workspace_root: PathBuf,
    directory: PathBuf,
    home: PathBuf,
}

impl OfficeLock {
    /// Takes the workspace's lock, or answers `None` when an office already runs there.
    pub fn take(workspace_root: &Path, home: &Path) -> std::io::Result<Option<Self>> {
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
        clear_announcement(workspace_root, home)?;

        Ok(Some(Self {
            file,
            workspace_root: workspace_root.canonicalize()?,
            directory,
            home: home.to_path_buf(),
        }))
    }

    /// Writes down in the person's home where and with which key the plugin's hook reports, and in the
    /// workspace by which name it finds that, then which process the office is, which says it is open.
    pub fn announce(&self, office_url: &str, hook_key: &HookKey) -> std::io::Result<()> {
        let executable = std::env::current_exe()?;
        let office_name = generate_secret(OFFICE_NAME_BYTES).map_err(std::io::Error::other)?;
        let offices = self.home.join(OFFICE_HOME_DIRECTORY).join(OFFICES_DIRECTORY);
        std::fs::create_dir_all(&offices)?;
        write_private_file(&self.directory.join(OFFICE_NAME_FILE_NAME), &format!("{office_name}\n"))?;
        write_private_file(
            &offices.join(office_name),
            &format!(
                "{office_url}\n{}\n{}\n{}\n",
                executable.display(),
                hook_key.as_str(),
                self.workspace_root.display()
            ),
        )?;

        std::fs::write(
            self.directory.join(PROCESS_ID_FILE_NAME),
            std::process::id().to_string(),
        )
    }
}

impl Drop for OfficeLock {
    /// Closing the file isn't enough: a program being started at that moment holds a copy of it.
    fn drop(&mut self) {
        if let Err(error) = clear_announcement(&self.workspace_root, &self.home) {
            tracing::warn!(%error, "couldn't clear the closed office's files");
        }
        if let Err(error) = self.file.unlock() {
            tracing::warn!(%error, "couldn't release the closed office's lock");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::OfficeLock;
    use crate::access::hook_key::HookKey;
    use crate::launch::constants::{OFFICE_NAME_FILE_NAME, RUN_DIRECTORY};
    use crate::launch::find_hook_target::find_hook_target;
    use crate::launch::read_office_process_id::read_office_process_id;

    #[test]
    fn lets_one_office_run_in_a_workspace_and_the_next_one_after_it_ended() {
        let workspace = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let first = OfficeLock::take(workspace.path(), home.path()).unwrap().unwrap();
        let hook_key = HookKey::generate().unwrap();
        first.announce("http://localhost:4100", &hook_key).unwrap();

        assert!(OfficeLock::take(workspace.path(), home.path()).unwrap().is_none());
        assert_eq!(read_office_process_id(workspace.path()), Some(std::process::id()));
        let hook_target = find_hook_target(&workspace.path().join(RUN_DIRECTORY), home.path())
            .unwrap()
            .unwrap();
        let executable = std::env::current_exe().unwrap();
        assert_eq!(
            std::fs::read_to_string(&hook_target).unwrap(),
            format!(
                "http://localhost:4100\n{}\n{}\n{}\n",
                executable.display(),
                hook_key.as_str(),
                workspace.path().canonicalize().unwrap().display()
            )
        );

        drop(first);

        assert_eq!(read_office_process_id(workspace.path()), None);
        assert!(!hook_target.exists());
        assert!(OfficeLock::take(workspace.path(), home.path()).unwrap().is_some());
    }

    #[test]
    fn leaves_the_office_of_another_workspace_its_file_however_a_run_folder_names_it() {
        let workspace = tempfile::tempdir().unwrap();
        let other_workspace = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let open = OfficeLock::take(workspace.path(), home.path()).unwrap().unwrap();
        open.announce("http://localhost:4100", &HookKey::generate().unwrap())
            .unwrap();
        let run_directory = workspace.path().join(RUN_DIRECTORY);
        let hook_target = find_hook_target(&run_directory, home.path()).unwrap().unwrap();
        let other_run_directory = other_workspace.path().join(RUN_DIRECTORY);
        std::fs::create_dir_all(&other_run_directory).unwrap();
        std::fs::copy(
            run_directory.join(OFFICE_NAME_FILE_NAME),
            other_run_directory.join(OFFICE_NAME_FILE_NAME),
        )
        .unwrap();

        drop(OfficeLock::take(other_workspace.path(), home.path()).unwrap().unwrap());

        assert!(hook_target.exists());
        assert!(!other_run_directory.join(OFFICE_NAME_FILE_NAME).exists());
    }

    #[test]
    fn frees_the_workspace_even_while_a_copy_of_the_locked_file_is_open() {
        let workspace = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let first = OfficeLock::take(workspace.path(), home.path()).unwrap().unwrap();
        let _copy = first.file.try_clone().unwrap();

        drop(first);

        assert!(OfficeLock::take(workspace.path(), home.path()).unwrap().is_some());
    }

    #[test]
    fn keeps_its_files_out_of_git() {
        let workspace = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();

        let _lock = OfficeLock::take(workspace.path(), home.path()).unwrap();

        let gitignore = workspace.path().join(".claude/office/run/.gitignore");
        assert_eq!(std::fs::read_to_string(gitignore).unwrap(), "*\n");
    }
}
