use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::{broadcast, watch};

use super::constants::{EVENT_REPLAY_LIMIT, LIVE_EVENT_CAPACITY};
use super::office_event::OfficeEvent;
use super::office_event_subscription::OfficeEventSubscription;
use super::office_work_tracker::OfficeWorkTracker;

/// `publish` keeps an event for pages that connect later, up to `EVENT_REPLAY_LIMIT`. `publish_live`
/// only sends it to pages connected now, for the busy activity of sessions outside the office, which
/// would otherwise push the office's own chat out of the replay. Publishing and subscribing take the
/// same lock, so a page that connects gets every event once, either replayed or live. Who is working is
/// noted before an event is sent, so whoever hears of it finds the office as the event left it.
#[derive(Debug)]
pub struct OfficeEventBus {
    replay: Mutex<VecDeque<OfficeEvent>>,
    sender: broadcast::Sender<OfficeEvent>,
    closing: watch::Sender<bool>,
    work: Arc<OfficeWorkTracker>,
}

impl Default for OfficeEventBus {
    fn default() -> Self {
        Self {
            replay: Mutex::new(VecDeque::new()),
            sender: broadcast::Sender::new(LIVE_EVENT_CAPACITY),
            closing: watch::Sender::new(false),
            work: Arc::default(),
        }
    }
}

impl OfficeEventBus {
    pub fn publish(&self, event: OfficeEvent) {
        let mut replay = self.replay.lock().unwrap_or_else(PoisonError::into_inner);
        if replay.len() == EVENT_REPLAY_LIMIT {
            replay.pop_front();
        }
        replay.push_back(event.clone());
        self.send_live(event);
    }

    pub fn publish_live(&self, event: OfficeEvent) {
        let _replay = self.replay.lock().unwrap_or_else(PoisonError::into_inner);
        self.send_live(event);
    }

    pub fn work(&self) -> &Arc<OfficeWorkTracker> {
        &self.work
    }

    pub fn subscribe(&self) -> OfficeEventSubscription {
        let replay = self.replay.lock().unwrap_or_else(PoisonError::into_inner);

        OfficeEventSubscription {
            replay: replay.iter().cloned().collect(),
            receiver: self.sender.subscribe(),
            closing: self.closing.subscribe(),
        }
    }

    /// Ends every page's event stream, which otherwise stays open for as long as the page does and
    /// keeps a stopping office running.
    pub fn close(&self) {
        self.closing.send_replace(true);
    }

    /// With no page connected there is nobody to send to, and the replay keeps what a later page
    /// needs, so a send that reaches nobody is no failure.
    fn send_live(&self, event: OfficeEvent) {
        self.work.note(&event);
        if self.sender.receiver_count() > 0 {
            self.sender.send(event).ok();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::OfficeEventBus;
    use crate::events::office_event::OfficeEvent;

    fn presence(actor_id: &str) -> OfficeEvent {
        OfficeEvent::PresenceChanged {
            actor_id: actor_id.to_owned(),
            present: true,
        }
    }

    #[tokio::test]
    async fn replays_kept_events_to_a_late_page_and_sends_it_every_later_one_live() {
        let bus = OfficeEventBus::default();
        bus.publish(presence("founder-octocat"));
        bus.publish_live(presence("session-1"));

        let mut subscription = bus.subscribe();
        bus.publish_live(OfficeEvent::SessionEnded {
            actor_id: "pm".to_owned(),
        });

        assert_eq!(subscription.replay, vec![presence("founder-octocat")]);
        assert_eq!(
            subscription.receiver.recv().await.unwrap(),
            OfficeEvent::SessionEnded {
                actor_id: "pm".to_owned()
            }
        );
    }
}
