use super::constants::ROLE_TITLES;
use crate::floor_plan::floor_plan::FloorPlan;
use crate::work::talk::speaker::Speaker;
use crate::workspace::work_agents::WorkAgents;

/// Every colleague with what to call it: the agent's own name, or else its part of the work.
pub fn name_roles(agents: &WorkAgents, floor_plan: &FloorPlan) -> [(Speaker, String); 4] {
    let [coordinator, builder, reviewer, tester] = ROLE_TITLES;
    [
        (Speaker::Coordinator, coordinator, &agents.planner),
        (Speaker::Builder, builder, &agents.builder),
        (Speaker::Reviewer, reviewer, &agents.reviewer),
        (Speaker::Tester, tester, &agents.tester),
    ]
    .map(|(speaker, title, agent)| {
        let person = agent.as_deref().and_then(|agent| {
            let occupant = floor_plan.occupants.iter().find(|occupant| occupant.id == agent)?;

            occupant.person.as_ref().map(|person| person.name.clone())
        });
        let name = person.map_or_else(|| title.to_owned(), |person| format!("{person} ({title})"));

        (speaker, name)
    })
}
