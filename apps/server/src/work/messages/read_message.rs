use super::owner_command::OwnerCommand;
use super::read_command::read_command;
use crate::work::flow::work_tools::WorkTools;
use crate::work::store::incoming_message::IncomingMessage;

/// What a message asks for when that is plain without a model. One with images never is.
pub fn read_message(tools: &WorkTools, message: &IncomingMessage) -> Option<OwnerCommand> {
    if !message.image_ids.is_empty() {
        return None;
    }

    read_command(&message.text, &tools.projects().configs, message.place.project())
}
