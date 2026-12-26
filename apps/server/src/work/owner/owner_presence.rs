use std::sync::atomic::{AtomicI64, Ordering};

use tokio::sync::watch;

use super::answering_guard::AnsweringGuard;

/// Whether the owner is still writing, and whether the office is still answering them.
#[derive(Debug, Default)]
pub struct OwnerPresence {
    last_sign: AtomicI64,
    last_message: AtomicI64,
    answering: watch::Sender<usize>,
}

impl OwnerPresence {
    pub fn note_message(&self, now: i64) {
        self.last_message.fetch_max(now, Ordering::Relaxed);
    }

    pub fn wrote_within(&self, now: i64, seconds: i64) -> bool {
        now - self.last_message.load(Ordering::Relaxed) < seconds
    }

    /// Notes that the owner may still be writing in Discord, where one thought often comes in several
    /// messages.
    pub fn note_sign(&self, now: i64) {
        self.last_sign.fetch_max(now, Ordering::Relaxed);
    }

    /// Whether the owner has been quiet for `wait` seconds.
    pub fn is_quiet(&self, now: i64, wait: i64) -> bool {
        now - self.last_sign.load(Ordering::Relaxed) >= wait
    }

    /// Holds back every reply until the guard is dropped, so what is answered together goes out together.
    pub fn answer(&self) -> AnsweringGuard<'_> {
        AnsweringGuard::new(&self.answering)
    }

    pub fn is_being_answered(&self) -> bool {
        *self.answering.borrow() > 0
    }

    /// How many answers are under way, now and later.
    pub fn subscribe(&self) -> watch::Receiver<usize> {
        self.answering.subscribe()
    }
}
