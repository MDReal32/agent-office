use std::path::Path;

use super::claude_project_folder_name::claude_project_folder_name;
use super::constants::{CLAUDE_PROJECTS_DIRECTORY, PROJECT_DIRECTORY_NAME_LIMIT};
use super::find_claude_config_directory::find_claude_config_directory;
use super::find_session_file::find_session_file;
use crate::settings::environment::Environment;

/// Gives the folder `to` a copy of a session of the folder `from`, since Claude Code resumes a conversation
/// only in the folder it was held in. Answers whether `to` has it now. `from` is a path without links, and
/// the folder itself may be gone by now.
pub fn copy_session(session_id: &str, from: &Path, to: &Path, environment: &Environment) -> std::io::Result<bool> {
    let to = to.canonicalize()?;
    if find_session_file(session_id, &to, environment).is_some() {
        return Ok(true);
    }
    let folder_name = claude_project_folder_name(&to);
    let file = find_session_file(session_id, from, environment);
    let (Some(file), Some(config)) = (file, find_claude_config_directory(environment)) else {
        return Ok(false);
    };
    if folder_name.len() > PROJECT_DIRECTORY_NAME_LIMIT {
        return Ok(false);
    }

    let folder = config.join(CLAUDE_PROJECTS_DIRECTORY).join(folder_name);
    std::fs::create_dir_all(&folder)?;
    std::fs::copy(&file, folder.join(file.file_name().unwrap_or_default()))?;

    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::copy_session;
    use crate::claude::claude_project_folder_name::claude_project_folder_name;
    use crate::settings::environment::Environment;

    #[test]
    fn takes_a_conversation_to_another_folder_and_leaves_the_first_one_alone() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().canonicalize().unwrap();
        let [from, to] = ["repository", "home"].map(|name| root.join(name));
        std::fs::create_dir(&from).unwrap();
        std::fs::create_dir(&to).unwrap();
        let projects = root.join("claude/projects");
        let kept = projects.join(claude_project_folder_name(&from));
        std::fs::create_dir_all(&kept).unwrap();
        std::fs::write(kept.join("talk.jsonl"), "said\n").unwrap();
        let environment = Environment::from([(
            "CLAUDE_CONFIG_DIR".to_owned(),
            root.join("claude").display().to_string(),
        )]);

        assert!(copy_session("talk", &from, &to, &environment).unwrap());
        assert!(!copy_session("gone", &from, &to, &environment).unwrap());

        let copy = projects.join(claude_project_folder_name(&to)).join("talk.jsonl");
        assert_eq!(std::fs::read_to_string(copy).unwrap(), "said\n");
        assert!(kept.join("talk.jsonl").exists());
    }

    #[test]
    fn takes_a_conversation_along_from_a_folder_that_is_gone() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().canonicalize().unwrap();
        let [from, to] = ["repository", "home"].map(|name| root.join(name));
        std::fs::create_dir(&to).unwrap();
        let projects = root.join("claude/projects");
        let kept = projects.join(claude_project_folder_name(&from));
        std::fs::create_dir_all(&kept).unwrap();
        std::fs::write(kept.join("talk.jsonl"), "said\n").unwrap();
        let environment = Environment::from([(
            "CLAUDE_CONFIG_DIR".to_owned(),
            root.join("claude").display().to_string(),
        )]);

        assert!(copy_session("talk", &from, &to, &environment).unwrap());

        let copy = projects.join(claude_project_folder_name(&to)).join("talk.jsonl");
        assert_eq!(std::fs::read_to_string(copy).unwrap(), "said\n");
    }
}
