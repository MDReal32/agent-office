use super::constants::{LAST_NEWS, PROGRESS_LIMIT, PROGRESS_MESSAGES, SENDING_ATTEMPT, UNTOLD_REST};
use super::note_kind::NoteKind;
use super::owner_message::OwnerMessage;
use super::progress_message::ProgressMessage;
use super::sending_attempt::SendingAttempt;
use crate::work::flow::work_tools::WorkTools;

/// Puts away what a sent message told, and remembers the message when it took on a feature, to show
/// its progress there. `message_id` is None when the message was refused.
pub fn settle_message(tools: &WorkTools, message: &OwnerMessage, message_id: Option<&str>) -> rusqlite::Result<()> {
    let store = &tools.store;
    let now = tools.clock.now();
    let note_ids: Vec<i64> = message.notes.iter().map(|note| note.id).collect();
    store.remove_notes(&note_ids)?;
    store.set_value(SENDING_ATTEMPT, &None::<SendingAttempt>)?;
    if message.notes.iter().any(|note| note.kind == NoteKind::News) {
        store.set_value(LAST_NEWS, &now)?;
    }
    if let Some(rest) = &message.rest {
        store.set_value(UNTOLD_REST, rest)?;
    }
    let feature_ids: Vec<i64> = message.notes.iter().flat_map(|note| note.feature_ids.clone()).collect();
    let Some(message_id) = message_id.filter(|_| !feature_ids.is_empty()) else {
        return Ok(());
    };
    let mut messages: Vec<ProgressMessage> = store.value(PROGRESS_MESSAGES)?.unwrap_or_default();
    messages.push(ProgressMessage {
        message_id: message_id.to_owned(),
        text: message.text.clone(),
        shown: message.text.clone(),
        feature_ids,
        edited_at: now,
    });
    let too_many = messages.len().saturating_sub(PROGRESS_LIMIT);
    messages.drain(..too_many);

    store.set_value(PROGRESS_MESSAGES, &messages)
}
