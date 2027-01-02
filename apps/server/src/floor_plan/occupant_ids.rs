use std::collections::HashSet;

use super::floor_plan::FloorPlan;

pub fn occupant_ids(plan: &FloorPlan) -> HashSet<String> {
    plan.occupants.iter().map(|occupant| occupant.id.clone()).collect()
}
