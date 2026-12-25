use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::choose_notes::choose_notes;
use crate::work::owner::constants::LAST_NEWS;
use crate::work::owner::note_kind::NoteKind;
use crate::work::owner::read_sending_moment::read_sending_moment;
use crate::work::owner::write_owner_message::write_owner_message;

/// Posts what the owner may be told now as one message in the office's chat. Discord sends only what
/// was posted here, so both show the same conversation.
pub fn post_due_notes(tools: &WorkTools) -> rusqlite::Result<()> {
    let (store, chat) = (&tools.store, &tools.chat);
    let (posted, waiting): (Vec<_>, Vec<_>) = store.notes()?.into_iter().partition(|note| note.in_chat);
    if !chat.is_on_discord() && !posted.is_empty() {
        store.remove_notes(&posted.iter().map(|note| note.id).collect::<Vec<_>>())?;
    }
    let notes = choose_notes(waiting, read_sending_moment(tools)?);
    if !notes.is_empty() {
        chat.say_as_coordinator(&write_owner_message(&notes, false));
        let ids: Vec<i64> = notes.iter().map(|note| note.id).collect();
        if chat.is_on_discord() {
            store.mark_in_chat(&ids)?;
        } else {
            store.remove_notes(&ids)?;
        }
    }
    if notes.iter().any(|note| note.kind == NoteKind::News) {
        store.set_value(LAST_NEWS, &tools.clock.now())?;
    }
    tools.outgoing.notify_one();

    Ok(())
}
