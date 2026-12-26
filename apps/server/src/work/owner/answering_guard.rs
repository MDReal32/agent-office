use tokio::sync::watch;

/// Counts one answer under way for as long as it lives.
#[derive(Debug)]
pub struct AnsweringGuard<'a> {
    answering: &'a watch::Sender<usize>,
}

impl<'a> AnsweringGuard<'a> {
    pub fn new(answering: &'a watch::Sender<usize>) -> Self {
        answering.send_modify(|count| *count += 1);

        Self { answering }
    }
}

impl Drop for AnsweringGuard<'_> {
    fn drop(&mut self) {
        self.answering.send_modify(|count| *count -= 1);
    }
}
