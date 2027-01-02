use super::choose_shown::choose_shown;
use super::choose_visible::choose_visible;
use super::describe_message::describe_message;
use super::speaker::Speaker;
use super::talk_service::TalkService;
use super::thread_part::ThreadPart;
use super::thread_view::ThreadView;

/// A part of a feature's thread as `speaker` may read it, one line for each message, or None when nothing is in it.
pub fn describe_talk(
    talk: &TalkService,
    feature_id: i64,
    speaker: Speaker,
    part: ThreadPart,
) -> rusqlite::Result<Option<ThreadView>> {
    let messages = choose_visible(talk.store.messages(feature_id)?, &talk.store.questions()?, speaker);
    let shown = choose_shown(&messages, speaker, part);
    let Some(last) = messages.last().filter(|_| !shown.is_empty()) else {
        return Ok(None);
    };
    let left_out = messages.len() - shown.len();
    let mut lines: Vec<String> = shown.iter().map(|message| describe_message(message, speaker)).collect();
    if part == ThreadPart::Newest && left_out > 0 {
        lines.insert(0, format!("({left_out} older messages are left out here.)"));
    }

    Ok(Some(ThreadView {
        text: lines.join("\n"),
        last_id: last.id,
    }))
}
