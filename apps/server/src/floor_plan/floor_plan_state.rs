use std::collections::HashSet;

use super::floor_plan::FloorPlan;

/// The plan as it stands, and the ids of those the workspace itself seated, as opposed to those the
/// office seated since.
#[derive(Debug, Clone)]
pub struct FloorPlanState {
    pub plan: FloorPlan,
    pub furnished_ids: HashSet<String>,
}
