use super::has_own_sections::has_own_sections;
use crate::work::flow::choose_step_agent::choose_step_agent;
use crate::work::flow::is_learned::is_learned;
use crate::work::flow::work_tools::WorkTools;
use crate::work::prompts::build_learner_role::build_learner_role;
use crate::work::prompts::build_learning_prompt::build_learning_prompt;
use crate::work::reports::brain_report::BrainReport;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::rules::list_unscoped_rules::list_unscoped_rules;
use crate::work::rules::rules_report::RulesReport;
use crate::work::talk::constants::REPLY_TOOLS;
use crate::work::talk::reading_task::ReadingTask;
use crate::work::talk::speaker::Speaker;

/// What the coordinator is asked to prepare the project, or nothing when it has a brain and no rule that
/// could load with less.
pub fn build_preparation_task(tools: &WorkTools, repository: &ProjectRepository) -> Option<ReadingTask> {
    let folder = repository.hub();
    let is_known = is_learned(repository);
    let unscoped_rules = list_unscoped_rules(&folder);
    if is_known && unscoped_rules.is_empty() && !has_own_sections(&folder) {
        return None;
    }
    let agent = choose_step_agent(tools, &repository.name, Speaker::Coordinator, None);
    let own = agent
        .instructions
        .as_deref()
        .map(|own| format!("\n\nWho you are in this company:\n\n{own}"))
        .unwrap_or_default();

    Some(ReadingTask {
        folder,
        allowed: &REPLY_TOOLS,
        instructions: format!("{}{own}", build_learner_role(is_known)),
        schema: if is_known {
            RulesReport::schema()
        } else {
            BrainReport::schema()
        },
        prompt: build_learning_prompt(&repository.name, is_known, &unscoped_rules),
        agent,
    })
}
