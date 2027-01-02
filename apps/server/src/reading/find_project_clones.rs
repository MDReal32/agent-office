use std::path::Path;

use super::list_folders::list_folders;
use super::project_clones::ProjectClones;
use crate::claude::claude_project_folder_name::claude_project_folder_name;
use crate::claude::constants::PROJECT_DIRECTORY_NAME_LIMIT;
use crate::work::repository::project_repository::ProjectRepository;

/// Each project under the office's work folder, with the start every Claude Code folder of its clones has.
/// Claude Code cuts a long folder name, so the start is cut the same way.
pub fn find_project_clones(work_directory: &Path) -> Vec<ProjectClones> {
    let Ok(work_directory) = work_directory.canonicalize() else {
        return Vec::new();
    };

    list_folders(&work_directory)
        .into_iter()
        .filter_map(|project_folder| {
            let project = project_folder.file_name()?.to_string_lossy().into_owned();
            let clones = claude_project_folder_name(&ProjectRepository::clones_folder(&project_folder));
            let mut session_folder_start = format!("{clones}-");
            session_folder_start.truncate(PROJECT_DIRECTORY_NAME_LIMIT);

            Some(ProjectClones {
                project,
                session_folder_start,
            })
        })
        .collect()
}
