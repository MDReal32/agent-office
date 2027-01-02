use super::office_event::OfficeEvent;
use crate::floor_plan::seating::Seating;

/// Puts an occupant's arrival before what they did, when they were only just given a desk, and the
/// leaving of whoever had to make room for them before that.
pub fn with_arrival(seating: Seating, events: Vec<OfficeEvent>) -> Vec<OfficeEvent> {
    if !seating.arrived {
        return events;
    }
    let left = seating.made_room.map(|actor_id| OfficeEvent::OccupantLeft { actor_id });
    let arrived = OfficeEvent::OccupantArrived {
        occupant: seating.occupant,
    };

    left.into_iter().chain([arrived]).chain(events).collect()
}
