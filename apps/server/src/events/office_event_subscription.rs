use tokio::sync::broadcast;

use super::office_event::OfficeEvent;

/// The events a page that connects now is sent first, and the receiver of every event after them.
#[derive(Debug)]
pub struct OfficeEventSubscription {
    pub replay: Vec<OfficeEvent>,
    pub receiver: broadcast::Receiver<OfficeEvent>,
}
