use super::choose_visible::choose_visible;
use super::constants::SHOWN_MESSAGES;
use super::speaker::Speaker;
use super::talk_message::TalkMessage;
use super::talk_service::TalkService;

/// A feature's thread as `speaker` may read it, one line for each message, or None while it is empty.
pub fn describe_talk(talk: &TalkService, feature_id: i64, speaker: Speaker) -> rusqlite::Result<Option<String>> {
    let messages = choose_visible(talk.store.messages(feature_id)?, &talk.store.questions()?, speaker);
    if messages.is_empty() {
        return Ok(None);
    }
    let first = messages.len().saturating_sub(SHOWN_MESSAGES);
    let lines: Vec<String> = messages[first..]
        .iter()
        .map(|message| describe(message, speaker))
        .collect();

    Ok(Some(lines.join("\n")))
}

fn describe(message: &TalkMessage, reader: Speaker) -> String {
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
