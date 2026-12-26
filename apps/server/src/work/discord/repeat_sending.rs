use futures_util::future::BoxFuture;
use tokio::sync::Notify;

use super::constants::{FORBIDDEN_WAIT, SEND_LOOK, SEND_RETRY, SEND_RETRY_LIMIT};
use super::send_error::SendError;

/// Does something with Discord over and over, for as long as the office runs: when it is woken, and
/// every few seconds for what became due. After a failure it waits, longer each time.
pub async fn repeat_sending<'a>(what: &str, woken: &Notify, send: impl Fn() -> BoxFuture<'a, Result<(), SendError>>) {
    let mut retry = SEND_RETRY;
    loop {
        let wait = match send().await {
            Ok(()) => {
                retry = SEND_RETRY;
                SEND_LOOK
            }
            Err(SendError::NotBefore { wait, reason }) => {
                tracing::warn!(what, reason, ?wait, "Discord has to be waited for");
                tokio::time::sleep(wait).await;
                continue;
            }
            Err(SendError::Forbidden(reason)) => {
                tracing::warn!(what, reason, "the bot may not do that in Discord");
                tokio::time::sleep(FORBIDDEN_WAIT).await;
                continue;
            }
            Err(error) => {
                tracing::warn!(what, %error, ?retry, "Discord doesn't take it yet");
                let wait = retry;
                retry = (retry * 2).min(SEND_RETRY_LIMIT);
                wait
            }
        };
        let is_woken = tokio::time::timeout(wait, woken.notified()).await;
        drop(is_woken);
    }
}
