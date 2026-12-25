use std::fmt::Debug;

use futures_util::future::BoxFuture;

use super::send_error::SendError;
use crate::work::service::work_service::WorkService;
use crate::work::store::outgoing_message::OutgoingMessage;

/// A way to talk with the owner, and with nobody else.
pub trait Messenger: Debug + Send + Sync {
    /// Hands the owner's messages to [`WorkService::receive`] for as long as the office runs, and
    /// comes back by itself after every break. It only ends when trying again can't help.
    fn listen<'a>(&'a self, work: &'a WorkService) -> BoxFuture<'a, ()>;

    fn send<'a>(&'a self, message: &'a OutgoingMessage) -> BoxFuture<'a, Result<(), SendError>>;
}
