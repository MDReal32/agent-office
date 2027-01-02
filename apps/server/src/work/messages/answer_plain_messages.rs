use super::answer_message::answer_message;
use super::read_message::read_message;
use crate::work::flow::step_error::StepError;
use crate::work::service::work_service::WorkService;

/// Answers every message that is plain, without a model or the network, so “pause” and “status” work
/// whatever the plan's limits are.
pub async fn answer_plain_messages(work: &WorkService) -> Result<(), StepError> {
    let _answering = work.tools.presence.answer();
    for message in work.tools.store.incoming()? {
        if let Some(command) = read_message(&work.tools, &message).filter(|command| !command.is_slow()) {
            answer_message(work, &message, command).await?;
        }
    }

    Ok(())
}
