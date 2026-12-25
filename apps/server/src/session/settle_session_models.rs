use super::session_role::SessionRole;
use crate::roster::agent_files_service::AgentFilesService;

/// The role with its agent's backup model and effort as the agent's file has them now, since Claude
/// Code reads neither for a session's main thread. An agent file that can't be read only costs the
/// session those two, never the answer.
pub fn settle_session_models(role: &SessionRole, agent_files: &AgentFilesService) -> SessionRole {
    let mut settled = role.clone();
    let Some(agent_id) = &role.agent else {
        return settled;
    };
    match agent_files.list() {
        Ok(agents) => {
            if let Some(agent) = agents.into_iter().find(|agent| &agent.id == agent_id) {
                settled.backup_model = agent.backup_model.filter(|backup| agent.model.as_ref() != Some(backup));
                settled.effort = agent.effort;
            }
        }
        Err(error) => tracing::warn!(
            error = error.message,
            agent_id,
            "the agent runs without its backup model"
        ),
    }

    settled
}
