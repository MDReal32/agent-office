use super::obey_command::obey_command;
use super::owner_command::OwnerCommand;
use crate::work::flow::step_error::StepError;
use crate::work::service::work_service::WorkService;
use crate::work::store::incoming_message::IncomingMessage;

/// Does what a message asks for, tells the owner, and puts the message away.
pub async fn answer_message(
    work: &WorkService,
    message: &IncomingMessage,
    command: OwnerCommand,
) -> Result<(), StepError> {
    let reply = obey_command(work, message, command).await?;
    work.tools.store.finish_incoming(message.id)?;
    work.tools.tell_owner(&reply);

    Ok(())
}
