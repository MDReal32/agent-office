use std::sync::atomic::{AtomicUsize, Ordering};

/// Counts one answer under way for as long as it lives.
#[derive(Debug)]
pub struct AnsweringGuard<'a> {
    answering: &'a AtomicUsize,
}

impl<'a> AnsweringGuard<'a> {
    pub fn new(answering: &'a AtomicUsize) -> Self {
        answering.fetch_add(1, Ordering::SeqCst);

        Self { answering }
    }
}

impl Drop for AnsweringGuard<'_> {
    fn drop(&mut self) {
        self.answering.fetch_sub(1, Ordering::SeqCst);
    }
}
