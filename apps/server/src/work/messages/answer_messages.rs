use crate::work::owner::owner_note::OwnerNote;
use crate::work::store::incoming_message::IncomingMessage;

const ONLY_A_PICTURE: &str = "(a picture)";

/// Has an answer go where the owner wrote the messages it answers. It quotes them when they were
/// written in the office, pictures included, since they aren't in Discord themselves.
pub fn answer_messages(answer: OwnerNote, messages: &[IncomingMessage]) -> OwnerNote {
    let answer = OwnerNote {
        place: messages
            .first()
            .map(|message| message.place.clone())
            .unwrap_or_default(),
        ..answer
    };
    if !messages.iter().all(IncomingMessage::is_from_office) {
        return answer;
    }
    let texts: Vec<&str> = messages
        .iter()
        .map(|message| message.text.trim())
        .filter(|text| !text.is_empty())
        .collect();
    let quote = if texts.is_empty() {
        ONLY_A_PICTURE.to_owned()
    } else {
        texts.join("\n")
    };

    OwnerNote {
        quote: Some(quote),
        image_ids: messages.iter().flat_map(|message| message.image_ids.clone()).collect(),
        ..answer
    }
}
