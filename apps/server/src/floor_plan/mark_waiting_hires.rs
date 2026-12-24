use super::floor_plan::FloorPlan;
use crate::hiring::hire::Hire;

/// Marks each agent still waiting for its pull request with it, so its desk shows it is being hired.
pub fn mark_waiting_hires(plan: &mut FloorPlan, hires: &[Hire]) {
    for hire in hires {
        for occupant in plan
            .occupants
            .iter_mut()
            .filter(|occupant| occupant.id == hire.agent.id)
        {
            occupant.hiring = Some(hire.pull_request.clone());
        }
    }
}
