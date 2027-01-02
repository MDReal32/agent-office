use tokio::sync::watch;
use tokio::time::timeout;

use super::constants::{MESSAGE_LOOK, SILENCE_LOOK};
use crate::work::service::work_service::WorkService;

/// Waits until it is time to look at the owner's messages: after one came and the owner stopped
/// writing, and every now and then for the ones that couldn't be answered yet.
pub async fn wait_for_messages(work: &WorkService, inbox: &mut watch::Receiver<()>) {
    let is_woken = timeout(MESSAGE_LOOK, inbox.changed()).await;
    drop(is_woken);
    let tools = &work.tools;
    while !tools
        .presence
        .is_quiet(tools.clock.now(), tools.config.owner_chat.wait_for_more_seconds)
    {
        tokio::time::sleep(SILENCE_LOOK).await;
    }
}
