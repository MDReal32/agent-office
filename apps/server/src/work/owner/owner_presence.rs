use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};

use super::answering_guard::AnsweringGuard;

/// Whether the owner is still writing, and whether the office is still answering them.
#[derive(Debug, Default)]
pub struct OwnerPresence {
    last_sign: AtomicI64,
    answering: AtomicUsize,
}

impl OwnerPresence {
    /// Notes that the owner wrote something or is typing.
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
        self.answering.load(Ordering::SeqCst) > 0
    }
}
