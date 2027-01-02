use std::path::Path;

use super::constants::{COORDINATOR_INSTRUCTIONS, COORDINATOR_PERSONALITY};
use super::read_own_coordinator::read_own_coordinator;
use super::session_error::SessionError;
use super::session_role::SessionRole;
use crate::workspace::office_config::OfficeConfig;

/// The coordinator runs as Claude Code's own main thread, told the office's instructions and then
/// the workspace's own.
pub fn build_coordinator_role(workspace_root: &Path, config: &OfficeConfig) -> Result<SessionRole, SessionError> {
    let own = read_own_coordinator(workspace_root, config)?;
    let instructions = [
        Some(COORDINATOR_INSTRUCTIONS),
        Some(COORDINATOR_PERSONALITY),
        own.instructions.as_deref(),
    ];

    Ok(SessionRole {
        agent: None,
        model: own.model,
        backup_model: own.backup_model,
        effort: own.effort,
        instructions: instructions.into_iter().flatten().collect::<Vec<_>>().join("\n\n"),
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
