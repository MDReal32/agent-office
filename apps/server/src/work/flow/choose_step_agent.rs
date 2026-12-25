use super::step_agent::StepAgent;
use super::work_tools::WorkTools;
use crate::work::tasks::task_phase::TaskPhase;

/// The workspace's agent for a step, with its own models, or one with the office's instructions alone.
pub fn choose_step_agent(tools: &WorkTools, phase: TaskPhase) -> StepAgent {
    let agents = &tools.config.agents;
    let (name, desk) = match phase {
        TaskPhase::Learn | TaskPhase::Plan => (&agents.planner, tools.coordinator.as_str()),
        TaskPhase::Build | TaskPhase::Fix => (&agents.builder, "builder"),
        TaskPhase::Review => (&agents.reviewer, "reviewer"),
        TaskPhase::TestLocally | TaskPhase::TestAlpha | TaskPhase::TestMobile => (&agents.tester, "tester"),
    };
    let unnamed = StepAgent {
        desk: desk.to_owned(),
        model: tools.config.model.clone(),
        backup_model: tools.config.backup_model.clone(),
        effort: tools.config.effort,
        instructions: None,
    };
    let Some(name) = name else {
        return unnamed;
    };
    let roster = tools.agent_files.list().unwrap_or_else(|error| {
        tracing::warn!(reason = error.message, "the agents' files can't be read");
        Vec::new()
    });
    let Some(agent) = roster.into_iter().find(|agent| agent.id == *name) else {
        tracing::warn!(
            name,
            "office.yml names an agent for the work that isn't in the workspace"
        );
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
