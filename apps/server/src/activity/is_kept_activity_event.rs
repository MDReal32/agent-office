use crate::events::office_event::OfficeEvent;

/// The activity a page that connects later still needs: who sits where, and what was said and planned
/// in each session. A tool call or a finished turn only matters while it happens.
pub fn is_kept_activity_event(event: &OfficeEvent) -> bool {
    matches!(
        event,
        OfficeEvent::OccupantArrived { .. }
            | OfficeEvent::OccupantLeft { .. }
            | OfficeEvent::ChatMessage(_)
            | OfficeEvent::PlanUpdated { .. }
    )
}
