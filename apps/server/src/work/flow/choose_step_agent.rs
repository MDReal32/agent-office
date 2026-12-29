use super::step_agent::StepAgent;
use super::work_tools::WorkTools;
use crate::floor_plan::list_agent_files::list_agent_files;
use crate::roster::read_agent_file::read_agent_file;
use crate::roster::roster_agent::RosterAgent;
use crate::session::read_own_coordinator::read_own_coordinator;
use crate::work::talk::speaker::Speaker;
use crate::workspace::repository_office::RepositoryOffice;

/// The agent for a part of a project's work, with its own models, or one with the office's instructions
/// alone. In an office home the project's repository says who does what, and its coordinator may have
/// picked the task's `builder`.
pub fn choose_step_agent(tools: &WorkTools, project: &str, speaker: Speaker, builder: Option<&str>) -> StepAgent {
    let office = tools.office_of(project);
    let office = office.as_deref();
    let work = office.map_or(&tools.config, |office| &office.config.work);
    let agents = &work.agents;
    let coordinator = office.map_or_else(|| tools.coordinator.clone(), |office| office.coordinator_desk.clone());
    let (name, desk) = match speaker {
        Speaker::Coordinator | Speaker::Owner => (agents.planner.as_deref(), coordinator),
        Speaker::Builder => (builder.or(agents.builder.as_deref()), "builder".to_owned()),
        Speaker::Reviewer => (agents.reviewer.as_deref(), "reviewer".to_owned()),
        Speaker::Tester => (agents.tester.as_deref(), "tester".to_owned()),
    };
    let unnamed = StepAgent {
        desk,
        model: work.model.clone(),
        backup_model: work.backup_model.clone(),
        effort: work.effort,
        instructions: None,
    };
    let Some(name) = name else {
        return match office {
            Some(office) if speaker == Speaker::Coordinator => be_coordinator_of(office, unnamed),
            _ => unnamed,
        };
    };
    let Some(agent) = find_agent(tools, office, name) else {
        tracing::warn!(name, project, "an agent named for the work isn't in the workspace");
        return unnamed;
    };

    StepAgent {
        desk: agent.id,
        backup_model: agent.backup_model.or(unnamed.backup_model),
        model: agent.model.unwrap_or(unnamed.model),
        effort: agent.effort.unwrap_or(unnamed.effort),
        instructions: Some(agent.instructions).filter(|text| !text.trim().is_empty()),
    }
}

fn be_coordinator_of(office: &RepositoryOffice, unnamed: StepAgent) -> StepAgent {
    let own = read_own_coordinator(&office.root, &office.config).unwrap_or_else(|error| {
        tracing::warn!(%error, repository = office.name, "the repository's coordinator can't be read");
        Default::default()
    });

    StepAgent {
        desk: unnamed.desk,
        model: own.model.unwrap_or(unnamed.model),
        backup_model: own.backup_model.or(unnamed.backup_model),
        effort: own.effort.unwrap_or(unnamed.effort),
        instructions: own.instructions,
    }
}

fn find_agent(tools: &WorkTools, office: Option<&RepositoryOffice>, name: &str) -> Option<RosterAgent> {
    let Some(office) = office else {
        let agents = tools.agent_files.list().unwrap_or_else(|error| {
            tracing::warn!(reason = error.message, "the agents' files can't be read");
            Vec::new()
        });
        return agents.into_iter().find(|agent| agent.id == name);
    };

    list_agent_files(&office.agents_directory())
        .unwrap_or_default()
        .iter()
        .filter_map(|file| read_agent_file(file).ok())
        .map(|file| file.agent)
        .find(|agent| agent.id == name)
}
