use std::path::Path;

use super::find_session_file::find_session_file;
use crate::settings::environment::Environment;

/// Whether Claude Code still has the session on disk to resume, among the workspace's sessions in
/// the Claude Code configuration the agents run with.
pub fn claude_session_exists(session_id: &str, workspace_root: &Path, environment: &Environment) -> bool {
    match workspace_root.canonicalize() {
        Ok(canonical) => find_session_file(session_id, &canonical, environment).is_some(),
        Err(error) => {
            tracing::warn!(%error, "the workspace's folder could not be resolved to look for a session");
            false
        }
    }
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
