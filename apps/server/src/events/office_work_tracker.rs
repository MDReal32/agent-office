use std::sync::{Mutex, MutexGuard, PoisonError};

use indexmap::IndexMap;
use jiff::Timestamp;
use tokio::sync::watch;

use super::constants::WORK_CHANGES_KEPT;
use super::office_event::OfficeEvent;
use super::open_work::OpenWork;

/// Keeps who is working in the office: an actor starts when its work starts or it uses a tool, and is
/// idle again once all of its work and its turn finished. It counts every actor the office hears of, sessions
/// outside the office included.
#[derive(Debug, Default)]
pub struct OfficeWorkTracker {
    working: Mutex<IndexMap<String, OpenWork>>,
    changes: watch::Sender<u64>,
    /// When each last started or stopped working, the latest at the end.
    changed_at: Mutex<IndexMap<String, Timestamp>>,
    /// The model that wrote the newest answer of each who works.
    models: Mutex<IndexMap<String, String>>,
}

impl OfficeWorkTracker {
    pub fn note(&self, event: &OfficeEvent) {
        match event {
            OfficeEvent::WorkStarted { actor_id, task_id, .. } => self.change(actor_id, |work| work.start(task_id)),
            OfficeEvent::WorkTool { actor_id, .. } => self.change(actor_id, OpenWork::note_tool),
            OfficeEvent::WorkFinished { actor_id, task_id, .. } => self.change(actor_id, |work| work.finish(task_id)),
            OfficeEvent::TurnFinished { actor_id, .. } | OfficeEvent::SessionEnded { actor_id } => {
                self.change(actor_id, OpenWork::finish_turn);
            }
            _ => {}
        }
    }

    pub fn is_working(&self, actor_id: &str) -> bool {
        self.lock().contains_key(actor_id)
    }

    /// When someone last started or stopped working since the office opened.
    pub fn changed_at(&self, actor_id: &str) -> Option<Timestamp> {
        let changed_at = self.changed_at.lock().unwrap_or_else(PoisonError::into_inner);

        changed_at.get(actor_id).copied()
    }

    pub fn note_model(&self, actor_id: &str, model: &str) {
        self.lock_models().insert(actor_id.to_owned(), model.to_owned());
    }

    /// The model someone works with right now, None while they rest or haven't answered yet.
    pub fn model_of(&self, actor_id: &str) -> Option<String> {
        self.lock_models()
            .get(actor_id)
            .filter(|_| self.is_working(actor_id))
            .cloned()
    }

    /// Everyone working but `except_actor_id`, in the order they started.
    pub fn busy_actors(&self, except_actor_id: &str) -> Vec<String> {
        self.lock()
            .keys()
            .filter(|actor_id| *actor_id != except_actor_id)
            .cloned()
            .collect()
    }

    /// Wakes its holder whenever someone starts or stops working.
    pub fn changes(&self) -> watch::Receiver<u64> {
        self.changes.subscribe()
    }

    fn change(&self, actor_id: &str, change: impl FnOnce(&mut OpenWork)) {
        let mut working = self.lock();
        let was_working = working.contains_key(actor_id);
        let work = working.entry(actor_id.to_owned()).or_default();
        change(work);
        let is_working = !work.is_empty();
        if !is_working {
            working.shift_remove(actor_id);
        }
        drop(working);
        if !is_working {
            self.lock_models().shift_remove(actor_id);
        }
        if is_working != was_working {
            self.note_change(actor_id);
            self.changes.send_modify(|count| *count += 1);
        }
    }

    fn note_change(&self, actor_id: &str) {
        let mut changed_at = self.changed_at.lock().unwrap_or_else(PoisonError::into_inner);
        changed_at.shift_remove(actor_id);
        changed_at.insert(actor_id.to_owned(), Timestamp::now());
        if changed_at.len() > WORK_CHANGES_KEPT {
            changed_at.shift_remove_index(0);
        }
    }

    fn lock_models(&self) -> MutexGuard<'_, IndexMap<String, String>> {
        self.models.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn lock(&self) -> MutexGuard<'_, IndexMap<String, OpenWork>> {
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
            detail: None,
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
    fn knows_the_newest_model_of_who_works_and_forgets_it_after() {
        let tracker = OfficeWorkTracker::default();
        tracker.note(&work_started("programmer"));
        assert_eq!(tracker.model_of("programmer"), None);

        tracker.note_model("programmer", "claude-fable-5-2");
        tracker.note_model("programmer", "claude-opus-5-6");
        assert_eq!(tracker.model_of("programmer").as_deref(), Some("claude-opus-5-6"));

        tracker.note(&turn_finished("programmer"));
        tracker.note(&work_started("programmer"));
        assert_eq!(tracker.model_of("programmer"), None);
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
    fn keeps_an_actor_working_while_the_office_s_own_work_goes_on() {
        let tracker = OfficeWorkTracker::default();
        let office_work = |task_id: &str| OfficeEvent::WorkStarted {
            actor_id: "coordinator".to_owned(),
            task_id: task_id.to_owned(),
            assignment: "Plan it".to_owned(),
        };
        let finished = |task_id: &str| OfficeEvent::WorkFinished {
            actor_id: "coordinator".to_owned(),
            task_id: task_id.to_owned(),
            status: WorkFinishedStatus::Completed,
            summary: String::new(),
            usage: None,
            session_id: None,
        };
        tracker.note(&work_started("coordinator"));
        tracker.note(&office_work("work-1"));
        tracker.note(&work_tool("coordinator"));

        tracker.note(&turn_finished("coordinator"));
        assert!(tracker.is_working("coordinator"));

        tracker.note(&work_tool("coordinator"));
        tracker.note(&finished("work-1"));
        assert!(!tracker.is_working("coordinator"));

        tracker.note(&office_work("work-2"));
        tracker.note(&work_started("coordinator"));
        tracker.note(&finished("work-2"));
        assert!(tracker.is_working("coordinator"));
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
