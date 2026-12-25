use std::sync::Arc;

use super::answer_other_messages::answer_other_messages;
use super::answer_plain_messages::answer_plain_messages;
use super::constants::MESSAGE_LOOK;
use crate::work::service::work_service::WorkService;

/// Answers the owner for as long as the office runs. The plain messages have a loop of their own, so
/// none waits for a model or the network.
pub async fn attend_messages(work: Arc<WorkService>) {
    let plain = async {
        let mut inbox = work.inbox.subscribe();
        loop {
            if let Err(error) = answer_plain_messages(&work).await {
                tracing::error!(%error, "the owner's messages can't be answered");
            }
            let is_woken = tokio::time::timeout(MESSAGE_LOOK, inbox.changed()).await;
            drop(is_woken);
        }
    };
    let other = async {
        let mut inbox = work.inbox.subscribe();
        loop {
            if let Err(error) = answer_other_messages(&work).await {
                tracing::error!(%error, "the owner's messages can't be answered");
            }
            let is_woken = tokio::time::timeout(MESSAGE_LOOK, inbox.changed()).await;
            drop(is_woken);
        }
    };

    tokio::join!(plain, other);
}
