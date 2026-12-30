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

    /// Does the work unless a server is held, and lets none be held before it is done. So whoever
    /// holds a server next finds what the work kept. Two such works are never done at once either, so
    /// neither finds what the other has half done. The work itself must not ask about the hold.
    pub fn unless_held<T>(&self, work: impl FnOnce() -> T) -> Option<T> {
        let held = self.lock();

        held.is_none().then(work)
    }

    fn lock(&self) -> MutexGuard<'_, Option<HeldServer>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::thread;
    use std::time::Duration;

    use super::ServerHold;
    use crate::work::discord::server::held_server::HeldServer;
    use crate::work::discord::server::office_mark::OfficeMark;

    fn server() -> HeldServer {
        HeldServer {
            server_id: "7".to_owned(),
            office: OfficeMark::new("Blog office", "other-id".to_owned()),
            invitation: "https://example.com/invite".to_owned(),
        }
    }

    #[test]
    fn does_the_work_only_while_no_server_is_held() {
        let hold = ServerHold::default();

        assert_eq!(hold.unless_held(|| "done"), Some("done"));
        hold.hold(server());
        assert_eq!(hold.unless_held(|| "done"), None);
        hold.release();
        assert_eq!(hold.unless_held(|| "done"), Some("done"));
    }

    #[test]
    fn holds_a_server_only_once_the_work_is_done() {
        let hold = ServerHold::default();

        thread::scope(|scope| {
            hold.unless_held(|| {
                let holding = scope.spawn(|| hold.hold(server()));
                thread::sleep(Duration::from_millis(100));

                assert!(!holding.is_finished(), "the hold waits for the work");
            });
        });

        assert_eq!(hold.held(), Some(server()));
    }

    #[test]
    fn does_one_work_at_a_time() {
        let hold = ServerHold::default();

        let other = thread::scope(|scope| {
            let other = hold.unless_held(|| {
                let other = scope.spawn(|| hold.unless_held(|| "done"));
                thread::sleep(Duration::from_millis(100));
                assert!(!other.is_finished(), "the other work waits");

                other
            });

            other.unwrap().join().unwrap()
        });

        assert_eq!(other, Some("done"));
    }
}
