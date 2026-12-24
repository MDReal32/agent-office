use std::io::ErrorKind;
use std::path::Path;

use super::constants::{HOOK_TARGET_FILE_NAME, PROCESS_ID_FILE_NAME};

/// Removes what an open office wrote about itself into its run folder, once it closed or before
/// another one opens after it crashed.
pub fn clear_announcement(run_directory: &Path) -> std::io::Result<()> {
    for name in [HOOK_TARGET_FILE_NAME, PROCESS_ID_FILE_NAME] {
        match std::fs::remove_file(run_directory.join(name)) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }

    Ok(())
}
