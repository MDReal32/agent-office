use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::floor_plan::floor_plan_service::FloorPlanService;

/// Draws somebody at work at their desk, which an agent without a file gets only now.
pub fn draw_work_started(
    events: &OfficeEventBus,
    floor_plan: &FloorPlanService,
    actor_id: &str,
    work_id: &str,
    assignment: &str,
) {
    let seating = floor_plan.seat(actor_id);
    if seating.arrived {
        events.publish(OfficeEvent::OccupantArrived {
            occupant: seating.occupant,
        });
    }
    events.publish(OfficeEvent::WorkStarted {
        actor_id: actor_id.to_owned(),
        task_id: work_id.to_owned(),
        assignment: assignment.to_owned(),
    });
}
