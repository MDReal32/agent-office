use std::sync::{Mutex, MutexGuard, PoisonError};

use tokio::sync::Notify;

use super::held_server::HeldServer;

/// The server the bot keeps off while it isn't this office's, so the owner's answers about it are
/// understood only then.
#[derive(Debug, Default)]
pub struct ServerHold {
    held: Mutex<Option<HeldServer>>,
    /// Wakes the bot when the owner answered about the server.
    pub answered: Notify,
}

impl ServerHold {
    pub fn hold(&self, server: HeldServer) {
        *self.lock() = Some(server);
    }

    pub fn release(&self) {
        *self.lock() = None;
    }

    pub fn held(&self) -> Option<HeldServer> {
        self.lock().clone()
    }

    fn lock(&self) -> MutexGuard<'_, Option<HeldServer>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
