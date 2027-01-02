use std::path::Path;

use super::constants::{OFFICE_NAME_FILE_NAME, PROCESS_ID_FILE_NAME};
use super::find_hook_target::find_hook_target;
use super::is_office_of_workspace::is_office_of_workspace;
use super::remove_if_there::remove_if_there;
use crate::workspace::office_layout::OfficeLayout;

/// Removes what an open office wrote about itself into its run folder and the person's home, once it
/// closed or before another one opens after it crashed. A run folder a repository brings may name
/// another workspace's office, whose file in the home stays.
pub fn clear_announcement(layout: &OfficeLayout, home: &Path) -> std::io::Result<()> {
    let run_directory = &layout.run_directory;
    if let Some(hook_target) = find_hook_target(run_directory, home)?
        && is_office_of_workspace(&hook_target, &layout.root)?
    {
        remove_if_there(&hook_target)?;
    }
    remove_if_there(&run_directory.join(OFFICE_NAME_FILE_NAME))?;

    remove_if_there(&run_directory.join(PROCESS_ID_FILE_NAME))
}
