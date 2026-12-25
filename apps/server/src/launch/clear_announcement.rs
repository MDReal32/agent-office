use std::path::Path;

use super::constants::{OFFICE_NAME_FILE_NAME, PROCESS_ID_FILE_NAME};
use super::find_hook_target::find_hook_target;
use super::remove_if_there::remove_if_there;

/// Removes what an open office wrote about itself into its run folder and the person's home, once it
/// closed or before another one opens after it crashed.
pub fn clear_announcement(run_directory: &Path, home: &Path) -> std::io::Result<()> {
    if let Some(hook_target) = find_hook_target(run_directory, home)? {
        remove_if_there(&hook_target)?;
    }
    remove_if_there(&run_directory.join(OFFICE_NAME_FILE_NAME))?;

    remove_if_there(&run_directory.join(PROCESS_ID_FILE_NAME))
}
