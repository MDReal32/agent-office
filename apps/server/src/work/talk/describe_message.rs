use super::speaker::Speaker;
use super::talk_message::TalkMessage;

/// One message as a line of the thread that `reader` is shown.
pub fn describe_message(message: &TalkMessage, reader: Speaker) -> String {
    let name = |speaker: Speaker| {
        if speaker == reader { "you" } else { speaker.name() }
    };
    let to = message.to.map(|to| format!(" to {}", name(to))).unwrap_or_default();

    format!(
        "- {}{to}: {}",
        name(message.speaker),
        message.text.replace('\n', "\n  ")
    )
}
