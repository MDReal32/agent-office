use std::sync::{Mutex, MutexGuard, PoisonError};

use indexmap::IndexSet;
use tokio::sync::watch;

use super::office_event::OfficeEvent;

/// Keeps who is working in the office: an actor starts when its work starts or it uses a tool, and is
/// idle again once its work or its turn finishes. It counts every actor the office hears of, sessions
/// outside the office included.
#[derive(Debug, Default)]
pub struct OfficeWorkTracker {
    working: Mutex<IndexSet<String>>,
    changes: watch::Sender<u64>,
}

impl OfficeWorkTracker {
    pub fn note(&self, event: &OfficeEvent) {
        match event {
            OfficeEvent::WorkStarted { actor_id, .. } | OfficeEvent::WorkTool { actor_id, .. } => {
                self.set_working(actor_id, true);
            }
            OfficeEvent::WorkFinished { actor_id, .. }
            | OfficeEvent::TurnFinished { actor_id, .. }
            | OfficeEvent::SessionEnded { actor_id } => {
                self.set_working(actor_id, false);
            }
            _ => {}
        }
    }

    pub fn is_working(&self, actor_id: &str) -> bool {
        self.lock().contains(actor_id)
    }

    /// Everyone working but `except_actor_id`, in the order they started.
    pub fn busy_actors(&self, except_actor_id: &str) -> Vec<String> {
        self.lock()
            .iter()
            .filter(|actor_id| *actor_id != except_actor_id)
            .cloned()
            .collect()
    }

    /// Wakes its holder whenever someone starts or stops working.
    pub fn changes(&self) -> watch::Receiver<u64> {
        self.changes.subscribe()
    }

    fn set_working(&self, actor_id: &str, working: bool) {
        let changed = if working {
            self.lock().insert(actor_id.to_owned())
        } else {
            self.lock().shift_remove(actor_id)
        };
        if changed {
            self.changes.send_modify(|count| *count += 1);
        }
    }

    fn lock(&self) -> MutexGuard<'_, IndexSet<String>> {
        self.working.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::OfficeWorkTracker;
    use crate::events::office_event::OfficeEvent;
    use crate::events::work_finished_status::WorkFinishedStatus;

    fn work_started(actor_id: &str) -> OfficeEvent {
        OfficeEvent::WorkStarted {
            actor_id: actor_id.to_owned(),
            task_id: "task".to_owned(),
            assignment: "Do it".to_owned(),
        }
    }

    fn work_tool(actor_id: &str) -> OfficeEvent {
        OfficeEvent::WorkTool {
            actor_id: actor_id.to_owned(),
            tool: "Bash".to_owned(),
        }
    }

    fn turn_finished(actor_id: &str) -> OfficeEvent {
        OfficeEvent::TurnFinished {
            actor_id: actor_id.to_owned(),
            cost_usd: 0.1,
            is_error: false,
        }
    }

    #[test]
    fn marks_an_actor_working_once_its_work_starts_or_it_uses_a_tool() {
        let tracker = OfficeWorkTracker::default();

        tracker.note(&work_started("programmer"));
        tracker.note(&work_tool("qa-e2e"));

        assert!(tracker.is_working("programmer"));
        assert!(tracker.is_working("qa-e2e"));
        assert_eq!(tracker.busy_actors("hr"), ["programmer", "qa-e2e"]);
        assert_eq!(tracker.busy_actors("programmer"), ["qa-e2e"]);
    }

    #[test]
    fn marks_an_actor_idle_once_its_work_or_its_turn_finishes() {
        let tracker = OfficeWorkTracker::default();
        tracker.note(&work_started("programmer"));
        tracker.note(&work_started("qa-e2e"));

        tracker.note(&turn_finished("programmer"));
        tracker.note(&OfficeEvent::WorkFinished {
            actor_id: "qa-e2e".to_owned(),
            task_id: "task".to_owned(),
            status: WorkFinishedStatus::Completed,
            summary: String::new(),
            usage: None,
            session_id: None,
        });

        assert!(tracker.busy_actors("hr").is_empty());
    }

    #[test]
    fn notifies_on_every_change_and_not_when_nothing_changed() {
        let tracker = OfficeWorkTracker::default();
        let changes = tracker.changes();

        tracker.note(&work_started("qa-e2e"));
        tracker.note(&work_tool("qa-e2e"));
        tracker.note(&turn_finished("qa-e2e"));
        tracker.note(&turn_finished("qa-e2e"));

        assert_eq!(*changes.borrow(), 2);
    }
}
