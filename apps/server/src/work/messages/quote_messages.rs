use crate::work::store::incoming_message::IncomingMessage;

/// What an answer quotes in Discord: the messages it answers, when the owner wrote them in the office,
/// so they aren't in Discord themselves.
pub fn quote_messages(messages: &[IncomingMessage]) -> Option<String> {
    let texts: Vec<&str> = messages.iter().map(|message| message.text.trim()).collect();

    messages
        .iter()
        .all(IncomingMessage::is_from_office)
        .then(|| texts.join("\n"))
}
