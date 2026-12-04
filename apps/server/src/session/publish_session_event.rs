use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;

/// A reply's streamed pieces go only to the pages open now: the whole message replaces them, and
/// they would otherwise push the chat out of the replay.
pub fn publish_session_event(events: &OfficeEventBus, event: OfficeEvent) {
    if matches!(event, OfficeEvent::ChatDelta { .. }) {
        events.publish_live(event);
    } else {
        events.publish(event);
    }
}
