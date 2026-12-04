use crate::events::office_event::OfficeEvent;
use crate::floor_plan::seating::Seating;

/// Puts an occupant's arrival before what they did, when they were only just given a desk.
pub fn with_arrival(seating: Seating, events: Vec<OfficeEvent>) -> Vec<OfficeEvent> {
    if !seating.arrived {
        return events;
    }
    let mut with_arrival = vec![OfficeEvent::OccupantArrived {
        occupant: seating.occupant,
    }];
    with_arrival.extend(events);

    with_arrival
}
