use super::constants::MESSAGE_QUOTE_LENGTH;
use crate::work::store::incoming_message::IncomingMessage;
use crate::work::text::shorten::shorten;

/// How an answer names the message it is about: by its first words, or by “that” when Discord quotes
/// it above the answer.
pub fn name_message(message: &IncomingMessage) -> String {
    if message.is_from_office() {
        return "that".to_owned();
    }

    format!("“{}”", shorten(&message.text, MESSAGE_QUOTE_LENGTH))
}
