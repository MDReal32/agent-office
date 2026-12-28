use super::choose_notes::choose_notes;
use super::constants::{ATTEMPT_LIFETIME, MESSAGE_LENGTH, SENDING_ATTEMPT};
use super::cut_message::cut_message;
use super::note_kind::NoteKind;
use super::owner_message::OwnerMessage;
use super::owner_note::OwnerNote;
use super::quote_lines::quote_lines;
use super::read_sending_moment::read_sending_moment;
use super::sending_attempt::SendingAttempt;
use super::sending_moment::SendingMoment;
use super::write_owner_message::write_owner_message;
use crate::work::flow::work_tools::WorkTools;

/// The next message to send now, or None, made of what the office's chat shows already and is said in one
/// place.
/// `connected_since` is when the office could last start telling the owner anything: what is older
/// becomes one summary. An answer the chat is about to show is waited for, so it comes in the same one.
pub fn prepare_message(tools: &WorkTools, connected_since: i64) -> rusqlite::Result<Option<OwnerMessage>> {
    let now = tools.clock.now();
    let store = &tools.store;
    let moment = read_sending_moment(tools)?;
    let (posted, waiting): (Vec<_>, Vec<_>) = store.notes()?.into_iter().partition(|note| note.in_chat);
    let moment = SendingMoment {
        is_talking: moment.is_talking || waiting.iter().any(|note| note.kind == NoteKind::Reply),
        last_news: None,
        ..moment
    };
    let mut notes = choose_notes(posted, moment);
    let attempt: Option<SendingAttempt> = store.value(SENDING_ATTEMPT)?.flatten();
    let is_second_try = attempt.is_some_and(|attempt| {
        let is_young = now - attempt.started_at < ATTEMPT_LIFETIME;
        let is_whole = attempt
            .note_ids
            .iter()
            .all(|id| notes.iter().any(|note| note.id == *id));
        if is_young && is_whole {
            notes.retain(|note| attempt.note_ids.contains(&note.id));
        }

        is_young && is_whole
    });
    if notes.is_empty() {
        return Ok(None);
    }
    let place = notes[0].place.clone();
    notes.retain(|note| note.place == place);
    if !is_second_try {
        let attempt = SendingAttempt {
            note_ids: notes.iter().map(|note| note.id).collect(),
            started_at: now,
        };
        store.set_value(SENDING_ATTEMPT, &attempt)?;
    }
    let was_away = notes.iter().any(|note| note.created_at < connected_since);
    let quoted: Vec<OwnerNote> = notes.iter().map(quote).collect();
    let (text, rest) = cut_message(&write_owner_message(&quoted, was_away), MESSAGE_LENGTH);

    Ok(Some(OwnerMessage {
        place,
        notes,
        text,
        rest,
    }))
}

fn quote(note: &OwnerNote) -> OwnerNote {
    let text = note.quote.as_ref().map_or_else(
        || note.text.clone(),
        |quote| format!("{}\n{}", quote_lines(quote), note.text.trim()),
    );

    OwnerNote { text, ..note.clone() }
}
