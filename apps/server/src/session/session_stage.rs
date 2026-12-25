use std::sync::Arc;

use super::coordinator_turns::CoordinatorTurns;
use super::session_lead::SessionLead;
use super::task_registry::TaskRegistry;
use crate::events::office_event_bus::OfficeEventBus;
use crate::floor_plan::floor_plan_service::FloorPlanService;

/// What a running session needs to be drawn: who leads it, its subagents' tasks, where they sit, and
/// for the coordinator who waits for its answers.
pub struct SessionStage {
    pub lead: SessionLead,
    pub tasks: Arc<TaskRegistry>,
    pub floor_plan: Arc<FloorPlanService>,
    pub events: Arc<OfficeEventBus>,
    pub turns: Option<Arc<CoordinatorTurns>>,
}
