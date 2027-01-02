use std::path::Path;

use super::project_clones::ProjectClones;

/// The project a Claude Code folder of sessions belongs to. One project's folder name can begin another's,
/// so the longest start wins.
pub fn find_session_project(session_folder: &Path, projects: &[ProjectClones]) -> Option<String> {
    let name = session_folder.file_name()?.to_string_lossy();

    projects
        .iter()
        .filter(|clones| name.starts_with(clones.session_folder_start.as_str()))
        .max_by_key(|clones| clones.session_folder_start.len())
        .map(|clones| clones.project.clone())
}
