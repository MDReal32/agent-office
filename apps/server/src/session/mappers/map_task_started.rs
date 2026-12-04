use super::mapping_context::MappingContext;
use crate::claude::messages::task_started::TaskStarted;
use crate::events::office_event::OfficeEvent;

/// A subagent starting its task sits down at its desk, arriving first when it had none.
pub fn map_task_started(message: &TaskStarted, context: &MappingContext) -> Vec<OfficeEvent> {
    let Some(subagent_type) = message.subagent_type.as_deref().filter(|_| !message.ambient) else {
        return Vec::new();
    };
    let seating = (context.seat_agent)(subagent_type);
    context
        .tasks
        .register(&message.task_id, message.tool_use_id.as_deref(), &seating.occupant.id);
    let started = OfficeEvent::WorkStarted {
        actor_id: seating.occupant.id.clone(),
        task_id: message.task_id.clone(),
        assignment: message.prompt.clone().unwrap_or_else(|| message.description.clone()),
    };
    if !seating.arrived {
        return vec![started];
    }

    vec![
        OfficeEvent::OccupantArrived {
            occupant: seating.occupant,
        },
        started,
    ]
}
