use serde::Serializer;
use serde::ser::SerializeSeq;

use super::chat_message_event::ChatMessageEvent;
use super::office_event::OfficeEvent;

/// Writes restored chat messages as the `chat.message` events they were, each with its `type`.
pub fn serialize_chat_messages<S: Serializer>(messages: &[ChatMessageEvent], serializer: S) -> Result<S::Ok, S::Error> {
    let mut sequence = serializer.serialize_seq(Some(messages.len()))?;
    for message in messages {
        sequence.serialize_element(&OfficeEvent::ChatMessage(message.clone()))?;
    }

    sequence.end()
}
