use std::path::{Path, PathBuf};

use super::claude_project_folder_name::claude_project_folder_name;
use super::constants::{CLAUDE_PROJECTS_DIRECTORY, PROJECT_DIRECTORY_NAME_LIMIT, SESSION_FILE_EXTENSION};
use super::find_claude_config_directory::find_claude_config_directory;
use crate::settings::environment::Environment;

/// Where Claude Code keeps a session of the folder `root`, a path without links, in the configuration
/// the agents run with, or `None` when it isn't there any more.
pub fn find_session_file(session_id: &str, root: &Path, environment: &Environment) -> Option<PathBuf> {
    let projects = find_claude_config_directory(environment)?.join(CLAUDE_PROJECTS_DIRECTORY);
    let session_file = format!("{session_id}.{SESSION_FILE_EXTENSION}");
    let folder_name = claude_project_folder_name(root);
    if folder_name.len() <= PROJECT_DIRECTORY_NAME_LIMIT {
        return Some(projects.join(folder_name).join(session_file)).filter(|file| file.is_file());
    }
    let prefix = format!("{}-", &folder_name[..PROJECT_DIRECTORY_NAME_LIMIT]);

    std::fs::read_dir(&projects)
        .ok()?
        .flatten()
        .filter(|folder| folder.file_name().to_string_lossy().starts_with(&prefix))
        .map(|folder| folder.path().join(&session_file))
        .find(|file| file.is_file())
}
