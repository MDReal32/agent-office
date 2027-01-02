use tokio::sync::broadcast::error::RecvError;

use crate::session::coordinator_turns::CoordinatorTurns;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_note::OwnerNote;

/// Passes on what the coordinator tells the owner by itself, such as after an agent it started is done.
/// The office's chat shows it already.
pub async fn tell_later_answers(tools: &WorkTools, turns: &CoordinatorTurns) {
    let mut answers = turns.later_answers();
    loop {
        match answers.recv().await {
            Ok(text) => tools.tell_owner(OwnerNote {
                in_chat: true,
                place: tools.chat.place(),
                feature_ids: tools.chat.take_new_features(),
                ..OwnerNote::reply(text)
            }),
            Err(RecvError::Lagged(count)) => {
                tracing::warn!(count, "answers of the coordinator's came too fast to pass on");
            }
            Err(RecvError::Closed) => return,
        }
    }
}
