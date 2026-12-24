use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::{broadcast, watch};

use super::constants::{EVENT_REPLAY_LIMIT, LIVE_EVENT_CAPACITY, OUTSIDE_EVENT_REPLAY_LIMIT};
use super::kept_event::KeptEvent;
use super::office_event::OfficeEvent;
use super::office_event_subscription::OfficeEventSubscription;
use super::office_work_tracker::OfficeWorkTracker;

/// `publish` keeps an event for pages that connect later, up to `EVENT_REPLAY_LIMIT`, and
/// `publish_from_outside` one of a session outside the office, up to a limit of their own.
/// `publish_live` only sends it to pages connected now, for what matters only while it happens. Publishing and subscribing take the
/// same lock, so a page that connects gets every event once, either replayed or live. Who is working is
/// noted before an event is sent, so whoever hears of it finds the office as the event left it.
#[derive(Debug)]
pub struct OfficeEventBus {
    replay: Mutex<VecDeque<KeptEvent>>,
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
        self.keep_and_send(event, false, EVENT_REPLAY_LIMIT);
    }

    pub fn publish_from_outside(&self, event: OfficeEvent) {
        self.keep_and_send(event, true, OUTSIDE_EVENT_REPLAY_LIMIT);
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
            replay: replay.iter().map(|kept| kept.event.clone()).collect(),
            receiver: self.sender.subscribe(),
            closing: self.closing.subscribe(),
        }
    }

    /// Ends every page's event stream, which otherwise stays open for as long as the page does and
    /// keeps a stopping office running.
    pub fn close(&self) {
        self.closing.send_replace(true);
    }

    /// Keeps the event among the others of its kind, in place of the oldest of them once there are
    /// `limit`.
    fn keep_and_send(&self, event: OfficeEvent, from_outside: bool, limit: usize) {
        let mut replay = self.replay.lock().unwrap_or_else(PoisonError::into_inner);
        let mut of_its_kind = replay
            .iter()
            .enumerate()
            .filter(|(_, kept)| kept.from_outside == from_outside)
            .map(|(position, _)| position);
        let oldest = of_its_kind.next();
        if of_its_kind.count() + 1 >= limit
            && let Some(oldest) = oldest
        {
            replay.remove(oldest);
        }
        replay.push_back(KeptEvent {
            event: event.clone(),
            from_outside,
        });
        self.send_live(event);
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
    use crate::events::constants::{EVENT_REPLAY_LIMIT, OUTSIDE_EVENT_REPLAY_LIMIT};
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

    #[test]
    fn keeps_the_office_own_events_however_much_the_sessions_outside_it_say() {
        let bus = OfficeEventBus::default();
        bus.publish(presence("founder-octocat"));
        for index in 0..=OUTSIDE_EVENT_REPLAY_LIMIT {
            bus.publish_from_outside(presence(&format!("session-{index}")));
        }

        let replay = bus.subscribe().replay;

        assert_eq!(replay.len(), 1 + OUTSIDE_EVENT_REPLAY_LIMIT);
        assert_eq!(replay[..2], [presence("founder-octocat"), presence("session-1")]);
    }

    #[test]
    fn drops_the_oldest_of_the_office_own_events_once_there_are_too_many() {
        let bus = OfficeEventBus::default();
        bus.publish_from_outside(presence("session-1"));
        for index in 0..=EVENT_REPLAY_LIMIT {
            bus.publish(presence(&format!("founder-{index}")));
        }

        let replay = bus.subscribe().replay;

        assert_eq!(replay.len(), 1 + EVENT_REPLAY_LIMIT);
        assert_eq!(replay[..2], [presence("session-1"), presence("founder-1")]);
    }
}
