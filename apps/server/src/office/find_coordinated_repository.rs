use crate::floor_plan::floor_plan::FloorPlan;

/// The repository whose own coordinator a conversation is with. None for the office's coordinator, who
/// talks with the founders, and for everyone else.
pub fn find_coordinated_repository(plan: &FloorPlan, conversation_id: &str) -> Option<String> {
    plan.occupants
        .iter()
        .find(|occupant| occupant.id == conversation_id && occupant.id != plan.coordinator)
        .and_then(|occupant| occupant.coordination.as_ref())
        .and_then(|coordination| coordination.repository.clone())
}
