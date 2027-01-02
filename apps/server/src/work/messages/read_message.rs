use super::owner_command::OwnerCommand;
use super::read_command::read_command;
use super::read_server_choice::read_server_choice;
use crate::work::flow::work_tools::WorkTools;
use crate::work::store::incoming_message::IncomingMessage;

/// What a message asks for when that is plain without a model. One with images never is. While the bot
/// keeps off a Discord server, an answer about it comes before any other command.
pub fn read_message(tools: &WorkTools, message: &IncomingMessage) -> Option<OwnerCommand> {
    if !message.image_ids.is_empty() {
        return None;
    }
    let is_held = tools.server_hold.held().is_some();
    let choice = read_server_choice(&message.text).filter(|_| is_held);

    choice
        .map(OwnerCommand::ServerAnswer)
        .or_else(|| read_command(&message.text, &tools.projects().configs, message.place.project()))
}
