use std::path::Path;

use super::constants::{PROCESS_ID_FILE_NAME, RUN_DIRECTORY};

/// The process of the office that is open in a workspace. It means something only while the office's
/// lock is held: a crashed office leaves its file behind.
pub fn read_office_process_id(workspace_root: &Path) -> Option<u32> {
    std::fs::read_to_string(workspace_root.join(RUN_DIRECTORY).join(PROCESS_ID_FILE_NAME))
        .ok()?
        .trim()
        .parse()
        .ok()
}
