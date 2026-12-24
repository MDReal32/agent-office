use tokio::sync::{broadcast, watch};

use super::office_event::OfficeEvent;

/// The events a page that connects now is sent first, the receiver of every event after them, and
/// whether the office is closing, when no more events come.
#[derive(Debug)]
pub struct OfficeEventSubscription {
    pub replay: Vec<OfficeEvent>,
    pub receiver: broadcast::Receiver<OfficeEvent>,
    pub closing: watch::Receiver<bool>,
}
