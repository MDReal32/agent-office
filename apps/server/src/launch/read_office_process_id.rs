use std::path::Path;

use super::constants::PROCESS_ID_FILE_NAME;

/// The process of the office that is open in a workspace. It means something only while the office's
/// lock is held: a crashed office leaves its file behind.
pub fn read_office_process_id(run_directory: &Path) -> Option<u32> {
    std::fs::read_to_string(run_directory.join(PROCESS_ID_FILE_NAME))
        .ok()?
        .trim()
        .parse()
        .ok()
}
