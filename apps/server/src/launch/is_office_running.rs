use std::fs::{File, TryLockError};
use std::io::ErrorKind;

use super::constants::LOCK_FILE_NAME;
use crate::workspace::office_layout::OfficeLayout;

/// Whether an office runs here now, told by its lock. It writes nothing, unlike taking the lock does.
pub fn is_office_running(layout: &OfficeLayout) -> std::io::Result<bool> {
    let lock = match File::open(layout.run_directory.join(LOCK_FILE_NAME)) {
        Ok(lock) => lock,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };

    match lock.try_lock() {
        Ok(()) => Ok(false),
        Err(TryLockError::WouldBlock) => Ok(true),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::is_office_running;
    use crate::launch::office_lock::OfficeLock;
    use crate::workspace::office_layout::OfficeLayout;

    #[test]
    fn tells_by_the_lock_and_leaves_the_folder_alone() {
        let workspace = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let layout = OfficeLayout::of_workspace(workspace.path());

        assert!(!is_office_running(&layout).unwrap());
        assert_eq!(std::fs::read_dir(workspace.path()).unwrap().count(), 0);

        let lock = OfficeLock::take(&layout, home.path()).unwrap().unwrap();
        assert!(is_office_running(&layout).unwrap());
        drop(lock);
        assert!(!is_office_running(&layout).unwrap());
    }
}
