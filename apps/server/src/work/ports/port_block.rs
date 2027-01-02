use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

/// The ports of one step, which are given back when this is dropped.
#[derive(Debug)]
pub struct PortBlock {
    pub first: u16,
    pub taken: Arc<Mutex<BTreeSet<u16>>>,
}

impl Drop for PortBlock {
    fn drop(&mut self) {
        self.taken
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.first);
    }
}
