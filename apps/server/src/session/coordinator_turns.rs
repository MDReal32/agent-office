use std::sync::{Mutex, MutexGuard, PoisonError};

use tokio::sync::{Mutex as TurnMutex, MutexGuard as TurnGuard, broadcast, oneshot, watch};

use super::constants::LATER_ANSWERS_KEPT;
use super::turn_end::TurnEnd;

/// Who the coordinator is talking with, and who waits for the end of its turn. The owner's own words
/// alone let it change the office's work.
#[derive(Debug)]
pub struct CoordinatorTurns {
    queue: TurnMutex<()>,
    asker: Mutex<Option<oneshot::Sender<TurnEnd>>>,
    is_under_way: watch::Sender<bool>,
    is_with_owner: watch::Sender<bool>,
    later: broadcast::Sender<String>,
}

impl Default for CoordinatorTurns {
    fn default() -> Self {
        Self {
            queue: TurnMutex::default(),
            asker: Mutex::default(),
            is_under_way: watch::Sender::new(false),
            is_with_owner: watch::Sender::new(false),
            later: broadcast::Sender::new(LATER_ANSWERS_KEPT),
        }
    }
}

impl CoordinatorTurns {
    /// Waits until the turn under way is over and everybody before had theirs, and keeps the place until
    /// the guard is dropped.
    pub async fn wait_for_turn(&self) -> TurnGuard<'_, ()> {
        let turn = self.queue.lock().await;
        self.wait_until_free().await;

        turn
    }

    /// Notes that somebody other than the owner wrote to the coordinator.
    pub fn note_other(&self) {
        self.is_with_owner.send_replace(false);
        self.is_under_way.send_replace(true);
    }

    /// Notes that the owner is asking something, and answers what tells how the turn ended.
    pub fn note_owner(&self) -> oneshot::Receiver<TurnEnd> {
        let (asker, end) = oneshot::channel();
        *self.lock() = Some(asker);
        self.is_with_owner.send_replace(true);
        self.is_under_way.send_replace(true);

        end
    }

    /// Notes that a turn goes on, which the coordinator may have begun by itself.
    pub fn note_going_on(&self) {
        self.is_under_way
            .send_if_modified(|is_under_way| !std::mem::replace(is_under_way, true));
    }

    /// Hands the end of a turn to whoever waits for it. A turn nobody asked for, such as one after an
    /// agent in the background is done, still belongs to the talk with the owner when they spoke last.
    pub fn end(&self, end: TurnEnd) {
        let asker = self.lock().take();
        self.is_under_way.send_replace(false);
        let unheard = match asker {
            Some(asker) => asker.send(end).err(),
            None => Some(end),
        };
        if let Some(Ok(text)) = unheard
            && self.is_with_owner()
            && !text.trim().is_empty()
        {
            let is_heard = self.later.send(text);
            drop(is_heard);
        }
    }

    pub async fn wait_until_free(&self) {
        let is_free = self
            .is_under_way
            .subscribe()
            .wait_for(|is_under_way| !is_under_way)
            .await
            .is_ok();
        debug_assert!(is_free, "the sender lives as long as this does");
    }

    pub fn is_with_owner(&self) -> bool {
        *self.is_with_owner.borrow()
    }

    /// What the coordinator says to the owner in turns nobody asked for.
    pub fn later_answers(&self) -> broadcast::Receiver<String> {
        self.later.subscribe()
    }

    fn lock(&self) -> MutexGuard<'_, Option<oneshot::Sender<TurnEnd>>> {
        self.asker.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use futures_util::FutureExt;

    use super::CoordinatorTurns;

    #[test]
    fn hands_the_end_of_a_turn_to_the_owner_who_asked() {
        let turns = CoordinatorTurns::default();
        let mut later = turns.later_answers();
        let mut end = turns.note_owner();

        turns.end(Ok("Two weeks.".to_owned()));

        assert_eq!(end.try_recv().unwrap(), Ok("Two weeks.".to_owned()));
        assert!(later.try_recv().is_err());
    }

    #[tokio::test]
    async fn keeps_everybody_waiting_through_a_turn_the_coordinator_began_itself() {
        let turns = CoordinatorTurns::default();
        turns.note_going_on();
        assert!(turns.wait_for_turn().now_or_never().is_none());

        turns.end(Ok(String::new()));

        assert!(turns.wait_for_turn().now_or_never().is_some());
    }

    #[test]
    fn tells_the_owner_of_a_later_turn_only_while_they_spoke_last() {
        let turns = CoordinatorTurns::default();
        let mut later = turns.later_answers();
        drop(turns.note_owner());
        turns.end(Err("no credits".to_owned()));
        turns.end(Ok("The study is done.".to_owned()));
        assert_eq!(later.try_recv().unwrap(), "The study is done.");

        turns.note_other();
        assert!(!turns.is_with_owner());
        turns.end(Ok("For somebody else.".to_owned()));

        assert!(later.try_recv().is_err());
    }
}
