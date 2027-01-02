use tokio::sync::mpsc;

use super::constants::WRITER_RECHECK_INTERVAL;
use super::writer_queue::WriterQueue;
use crate::session::agent_message::AgentMessage;

/// Holds a writer's messages until the office is free and the checkout clean and pushed, looking
/// again whenever someone starts or stops working, and on an interval, since the checkout changes
/// without an event. A message to a writer already at work joins that work at once.
pub async fn run_writer_queue(queue: WriterQueue, mut messages: mpsc::UnboundedReceiver<AgentMessage>) {
    let mut changes = queue.delivery.tools.events.work().changes();
    let mut held = Vec::new();
    let mut is_wait_told = true;
    loop {
        tokio::select! {
            message = messages.recv() => {
                let Some(message) = message else {
                    return;
                };
                if queue.is_working() {
                    queue.deliver(&message);
                    continue;
                }
                held.push(message);
                is_wait_told = false;
            }
            _ = changes.changed(), if !held.is_empty() => {}
            () = tokio::time::sleep(WRITER_RECHECK_INTERVAL), if !held.is_empty() => {}
        }
        let reasons = queue.try_to_deliver(&mut held).await;
        if !reasons.is_empty() && !is_wait_told {
            queue.say_why_it_waits(&reasons);
            is_wait_told = true;
        }
    }
}
