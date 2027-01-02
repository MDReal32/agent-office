use super::constants::{LAST_NEWS, SENDING_ATTEMPT, UNTOLD_REST};
use super::note_kind::NoteKind;
use super::owner_message::OwnerMessage;
use super::sending_attempt::SendingAttempt;
use crate::work::flow::work_tools::WorkTools;

/// Puts away what a message told, once it was sent or refused.
pub fn settle_message(tools: &WorkTools, message: &OwnerMessage) -> rusqlite::Result<()> {
    let store = &tools.store;
    let note_ids: Vec<i64> = message.notes.iter().map(|note| note.id).collect();
    store.remove_notes(&note_ids)?;
    store.set_value(SENDING_ATTEMPT, &None::<SendingAttempt>)?;
    if message.notes.iter().any(|note| note.kind == NoteKind::News) {
        store.set_value(LAST_NEWS, &tools.clock.now())?;
    }
    if let Some(rest) = &message.rest {
        store.set_value(&format!("{UNTOLD_REST}{}", message.place.key()), rest)?;
    }

    Ok(())
}
