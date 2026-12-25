use crate::floor_plan::floor_plan::FloorPlan;
use crate::workspace::work_agents::WorkAgents;

/// Each part of the work with what to call who does it: the agent's own name, or else the part's.
pub fn name_roles(agents: &WorkAgents, floor_plan: &FloorPlan) -> [(&'static str, String); 4] {
    [
        ("planner", "Planner", &agents.planner),
        ("builder", "Builder", &agents.builder),
        ("reviewer", "Reviewer", &agents.reviewer),
        ("tester", "QA", &agents.tester),
    ]
    .map(|(part, title, agent)| {
        let person = agent.as_deref().and_then(|agent| {
            let occupant = floor_plan.occupants.iter().find(|occupant| occupant.id == agent)?;

            occupant.person.as_ref().map(|person| person.name.clone())
        });
        let name = person.map_or_else(|| title.to_owned(), |person| format!("{person} ({title})"));

        (part, name)
    })
}
