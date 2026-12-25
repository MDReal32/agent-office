use std::sync::Arc;

use super::answer_other_messages::answer_other_messages;
use super::answer_plain_messages::answer_plain_messages;
use super::wait_for_messages::wait_for_messages;
use crate::work::service::work_service::WorkService;

/// Answers the owner for as long as the office runs, each time they stopped writing. The plain messages
/// have a loop of their own, so none is obeyed late because of a model or the network.
pub async fn attend_messages(work: Arc<WorkService>) {
    let plain = async {
        let mut inbox = work.inbox.subscribe();
        loop {
            wait_for_messages(&work, &mut inbox).await;
            if let Err(error) = answer_plain_messages(&work).await {
                tracing::error!(%error, "the owner's messages can't be answered");
            }
            work.tools.outgoing.notify_one();
        }
    };
    let other = async {
        let mut inbox = work.inbox.subscribe();
        loop {
            wait_for_messages(&work, &mut inbox).await;
            if let Err(error) = answer_other_messages(&work).await {
                tracing::error!(%error, "the owner's messages can't be answered");
            }
            work.tools.outgoing.notify_one();
        }
    };

    tokio::join!(plain, other);
}
