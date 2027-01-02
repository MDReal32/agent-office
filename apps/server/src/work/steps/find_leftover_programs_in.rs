use std::path::Path;

use super::is_started_by::is_started_by;
use super::list_programs::list_programs;

/// The process ids of the programs in `folder` that nobody of the office runs any more. A colleague who
/// reads there for an answer isn't one of them.
pub async fn find_leftover_programs_in(folder: &Path) -> Vec<u32> {
    let folder = folder.canonicalize().unwrap_or_else(|_| folder.to_path_buf());
    let office = std::process::id();
    let programs = list_programs().await;

    programs
        .iter()
        .filter(|program| program.process_id != office && program.folder.starts_with(&folder))
        .filter(|program| !is_started_by(office, program, &programs))
        .map(|program| program.process_id)
        .collect()
}
