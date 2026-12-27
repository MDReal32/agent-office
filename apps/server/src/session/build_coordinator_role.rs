use std::path::Path;

use super::constants::{COORDINATOR_INSTRUCTIONS, COORDINATOR_PERSONALITY};
use super::session_error::SessionError;
use super::session_role::SessionRole;
use crate::roster::read_agent_file::read_agent_file;
use crate::workspace::office_config::OfficeConfig;

/// The coordinator runs as Claude Code's own main thread, told the office's instructions and then
/// the workspace's own: from the file `office.yml` names, or else from the coordinator's agent file.
/// What `office.yml` says of its model and effort goes before what that file says.
pub fn build_coordinator_role(workspace_root: &Path, config: &OfficeConfig) -> Result<SessionRole, SessionError> {
    let coordinator = &config.coordinator;
    let agent_file = workspace_root
        .join(&config.agents)
        .join(format!("{}.md", coordinator.agent));
    let agent = agent_file
        .is_file()
        .then(|| read_agent_file(&agent_file))
        .transpose()?
        .map(|file| file.agent);
    let workspace_instructions = match &coordinator.instructions {
        Some(file) => {
            let path = workspace_root.join(file);
            std::fs::read_to_string(&path).map_err(|source| SessionError::CoordinatorInstructions { path, source })?
        }
        None => agent
            .as_ref()
            .map(|agent| agent.instructions.clone())
            .unwrap_or_default(),
    };
    let instructions = [
        COORDINATOR_INSTRUCTIONS,
        COORDINATOR_PERSONALITY,
        workspace_instructions.trim(),
    ]
    .into_iter()
    .filter(|text| !text.is_empty())
    .collect::<Vec<_>>()
    .join("\n\n");
    let of_agent = agent.as_ref();

    Ok(SessionRole {
        agent: None,
        model: coordinator
            .model
            .clone()
            .or_else(|| of_agent.and_then(|agent| agent.model.clone())),
        backup_model: coordinator
            .backup_model
            .clone()
            .or_else(|| of_agent.and_then(|agent| agent.backup_model.clone())),
        effort: coordinator.effort.or_else(|| of_agent.and_then(|agent| agent.effort)),
        instructions,
        settings: None,
    })
}

#[cfg(test)]
mod tests {
    use super::build_coordinator_role;
    use crate::claude::effort_level::EffortLevel;
    use crate::workspace::office_config::OfficeConfig;

    const AGENT: &str = "---
name: pm
model: opus
backup-model: sonnet
effort: high
---

Hand the work out.
";

    #[test]
    fn takes_the_role_from_the_agent_file_and_office_yml_before_it() {
        let workspace = tempfile::tempdir().unwrap();
        let agents = workspace.path().join(".claude/agents");
        std::fs::create_dir_all(&agents).unwrap();
        std::fs::write(workspace.path().join("ours.md"), "Ours.").unwrap();
        let role_of = |coordinator: &str| {
            let config: OfficeConfig = serde_norway::from_str(&format!("coordinator: {{{coordinator}}}")).unwrap();
            build_coordinator_role(workspace.path(), &config).unwrap()
        };

        assert_eq!(role_of("agent: pm").model, None);
        std::fs::write(agents.join("pm.md"), AGENT).unwrap();

        let from_file = role_of("agent: pm");
        assert!(from_file.instructions.ends_with("Hand the work out."));
        assert_eq!(from_file.model.as_deref(), Some("opus"));
        assert_eq!(from_file.backup_model.as_deref(), Some("sonnet"));
        assert_eq!(from_file.effort, Some(EffortLevel::High));

        let from_config = role_of("agent: pm, model: fable, instructions: ours.md");
        assert!(from_config.instructions.ends_with("Ours."));
        assert_eq!(from_config.model.as_deref(), Some("fable"));
        assert_eq!(from_config.effort, Some(EffortLevel::High));
    }
}
