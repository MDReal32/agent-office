use super::obey_command::obey_command;
use super::owner_command::OwnerCommand;
use super::quote_messages::quote_messages;
use crate::work::flow::step_error::StepError;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::service::work_service::WorkService;
use crate::work::store::incoming_message::IncomingMessage;

/// Does what a message asks for, notes the answer for the owner, and puts the message away.
pub async fn answer_message(
    work: &WorkService,
    message: &IncomingMessage,
    command: OwnerCommand,
) -> Result<(), StepError> {
    let _answering = work.tools.presence.answer();
    let reply = obey_command(work, message, command).await?;
    work.tools.tell_owner(OwnerNote {
        quote: quote_messages(std::slice::from_ref(message)),
        ..reply
    });

    Ok(work.tools.store.finish_incoming(message.id)?)
}
