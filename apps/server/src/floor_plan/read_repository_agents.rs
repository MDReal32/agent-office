use super::list_agent_files::list_agent_files;
use super::read_workspace_agent::read_workspace_agent;
use super::workspace_agent::WorkspaceAgent;
use crate::workspace::repository_office::RepositoryOffice;

/// The agents of a home's repository but its coordinator. A file that can't be read, or a second one of the
/// same name, costs only its own agent, so that one repository never keeps the office from opening.
pub fn read_repository_agents(office: &RepositoryOffice) -> Vec<WorkspaceAgent> {
    let files = list_agent_files(&office.agents_directory()).unwrap_or_else(|error| {
        tracing::warn!(%error, repository = office.name, "the repository's agents can't be listed");
        Vec::new()
    });
    let mut agents: Vec<WorkspaceAgent> = Vec::with_capacity(files.len());
    for file in &files {
        match read_workspace_agent(file) {
            Ok(agent) if agent.id == office.config.coordinator.agent => {}
            Ok(agent) if agents.iter().any(|other| other.id == agent.id) => {
                tracing::warn!(
                    agent = agent.id,
                    repository = office.name,
                    "another agent has that name too"
                );
            }
            Ok(agent) => agents.push(agent),
            Err(error) => tracing::warn!(%error, repository = office.name, "an agent is left out"),
        }
    }

    agents
}
