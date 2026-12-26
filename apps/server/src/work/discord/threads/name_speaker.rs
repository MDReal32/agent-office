use super::constants::OWNER_NAME;
use crate::work::discord::server::name_roles::name_roles;
use crate::work::flow::work_tools::WorkTools;
use crate::work::talk::speaker::Speaker;

/// The name a speaker has in the threads, the same as its role's.
pub fn name_speaker(tools: &WorkTools, speaker: Speaker) -> String {
    name_roles(&tools.config.agents, &tools.floor_plan.current())
        .into_iter()
        .find(|(colleague, _)| *colleague == speaker)
        .map_or_else(|| OWNER_NAME.to_owned(), |(_, name)| name)
}
