use std::path::Path;

use super::setup_error::SetupError;
use super::starting_agents::StartingAgents;

/// Writes the office's starting agents into the workspace's agents folder, leaving a file of the same
/// name that is already there as it is: from then on it is the workspace's own. Answers each file with
/// whether it was written.
pub fn write_starting_agents(agents_directory: &Path) -> Result<Vec<(String, bool)>, SetupError> {
    StartingAgents::iter()
        .map(|name| {
            let file = agents_directory.join(name.as_ref());
            if file.exists() {
                return Ok((name.into_owned(), false));
            }
            let failed = |error: std::io::Error| SetupError::Write {
                file: file.clone(),
                problem: error.to_string(),
            };
            std::fs::create_dir_all(agents_directory).map_err(failed)?;
            let text = StartingAgents::get(&name).map(|agent| agent.data).unwrap_or_default();
            std::fs::write(&file, text).map_err(failed)?;

            Ok((name.into_owned(), true))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::write_starting_agents;

    #[test]
    fn writes_hr_and_keeps_an_agent_that_is_already_there() {
        let workspace = tempfile::tempdir().unwrap();
        let agents = workspace.path().join(".claude/agents");

        assert_eq!(write_starting_agents(&agents).unwrap(), [("hr.md".to_owned(), true)]);
        std::fs::write(agents.join("hr.md"), "ours").unwrap();
        assert_eq!(write_starting_agents(&agents).unwrap(), [("hr.md".to_owned(), false)]);

        assert_eq!(std::fs::read_to_string(agents.join("hr.md")).unwrap(), "ours");
    }
}
