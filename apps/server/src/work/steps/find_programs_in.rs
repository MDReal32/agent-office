use std::path::Path;

use super::list_programs::list_programs;

/// The process ids of the programs whose working folder is `folder` or inside it, the office's own
/// left out.
pub async fn find_programs_in(folder: &Path) -> Vec<u32> {
    let folder = folder.canonicalize().unwrap_or_else(|_| folder.to_path_buf());

    list_programs()
        .await
        .into_iter()
        .filter(|program| program.process_id != std::process::id() && program.folder.starts_with(&folder))
        .map(|program| program.process_id)
        .collect()
}
