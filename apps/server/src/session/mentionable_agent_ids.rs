use crate::floor_plan::constants::SESSION_DESK_PREFIX;
use crate::floor_plan::floor_plan::FloorPlan;
use crate::floor_plan::occupant_kind::OccupantKind;

/// The agents a founder can address in the chat with `@<agent>`: every agent at a desk but the
/// coordinators, of whom the office's own reads every message anyway, and the desks of Claude Code sessions outside the
/// office.
pub fn mentionable_agent_ids(plan: &FloorPlan) -> Vec<String> {
    plan.occupants
        .iter()
        .filter(|occupant| {
            occupant.kind == OccupantKind::Agent
                && occupant.id != plan.coordinator
                && occupant.coordination.is_none()
                && !occupant.id.starts_with(SESSION_DESK_PREFIX)
        })
        .map(|occupant| occupant.id.clone())
        .collect()
}
