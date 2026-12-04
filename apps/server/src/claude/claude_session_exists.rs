use std::path::Path;

use super::claude_project_folder_name::claude_project_folder_name;
use super::constants::{CLAUDE_PROJECTS_DIRECTORY, PROJECT_DIRECTORY_NAME_LIMIT, SESSION_FILE_EXTENSION};
use super::find_claude_config_directory::find_claude_config_directory;
use crate::settings::environment::Environment;

/// Whether Claude Code still has the session on disk to resume, among the workspace's sessions in
/// the Claude Code configuration the agents run with.
pub fn claude_session_exists(session_id: &str, workspace_root: &Path, environment: &Environment) -> bool {
    let Some(projects) =
        find_claude_config_directory(environment).map(|directory| directory.join(CLAUDE_PROJECTS_DIRECTORY))
    else {
        return false;
    };
    let workspace_root = match workspace_root.canonicalize() {
        Ok(canonical) => canonical,
        Err(error) => {
            tracing::warn!(%error, "the workspace's folder could not be resolved to look for a session");
            return false;
        }
    };
    let session_file = format!("{session_id}.{SESSION_FILE_EXTENSION}");
    let folder_name = claude_project_folder_name(&workspace_root);
    if folder_name.len() <= PROJECT_DIRECTORY_NAME_LIMIT {
        return projects.join(folder_name).join(session_file).is_file();
    }
    let prefix = format!("{}-", &folder_name[..PROJECT_DIRECTORY_NAME_LIMIT]);
    let Ok(folders) = std::fs::read_dir(&projects) else {
        return false;
    };

    folders.flatten().any(|folder| {
        folder.file_name().to_string_lossy().starts_with(&prefix) && folder.path().join(&session_file).is_file()
    })
}

#[cfg(test)]
mod tests {
    use super::claude_session_exists;
    use crate::claude::claude_project_folder_name::claude_project_folder_name;
    use crate::settings::environment::Environment;

    #[test]
    fn finds_a_session_claude_code_keeps_for_the_workspace_in_its_configuration() {
        let workspace = tempfile::tempdir().unwrap();
        let config = tempfile::tempdir().unwrap();
        let folder = config
            .path()
            .join("projects")
            .join(claude_project_folder_name(&workspace.path().canonicalize().unwrap()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("kept.jsonl"), "{}\n").unwrap();
        let environment = Environment::from([(
            "CLAUDE_CONFIG_DIR".to_owned(),
            config.path().to_string_lossy().into_owned(),
        )]);

        assert!(claude_session_exists("kept", workspace.path(), &environment));
        assert!(!claude_session_exists("gone", workspace.path(), &environment));
    }
}
