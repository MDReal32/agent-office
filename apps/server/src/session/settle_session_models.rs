use super::lead_seat::LeadSeat;
use super::session_role::SessionRole;
use crate::roster::agent_files_service::AgentFilesService;
use crate::roster::list_readable_agents::list_readable_agents;

/// The role with its agent's backup model and effort as the agent's file has them now, since Claude
/// Code reads neither for a session's main thread. An agent file that can't be read only costs the
/// session those two, never the answer.
pub fn settle_session_models(seat: &LeadSeat, agent_files: &AgentFilesService) -> SessionRole {
    let mut settled = seat.role.clone();
    let Some(agent_id) = &seat.role.agent else {
        return settled;
    };
    let agents = seat
        .agents_directory
        .as_ref()
        .map_or_else(|| agent_files.list(), |directory| Ok(list_readable_agents(directory)));
    match agents {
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
