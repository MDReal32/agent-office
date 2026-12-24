use super::office_event::OfficeEvent;

/// An event kept for the pages that connect later, and whether it came from a session outside the
/// office.
#[derive(Debug)]
pub struct KeptEvent {
    pub event: OfficeEvent,
    pub from_outside: bool,
}
