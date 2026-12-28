use super::answer_messages::answer_messages;
use super::constants::{ANSWER_TRIES, MESSAGE_TRIES};
use super::name_message::name_message;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::service::work_service::WorkService;
use crate::work::store::incoming_message::IncomingMessage;

/// Counts a try to answer `messages` that failed, and after the last one says so and puts them away.
pub fn give_up_after_some_tries(work: &WorkService, messages: &[IncomingMessage], error: &str) -> rusqlite::Result<()> {
    let store = &work.tools.store;
    tracing::warn!(error, "a message of the owner's can't be answered yet");
    let Some(first) = messages.first() else {
        return Ok(());
    };
    let (id, tries): (i64, u32) = store.value(MESSAGE_TRIES)?.unwrap_or_default();
    let tries = if id == first.id { tries + 1 } else { 1 };
    store.set_value(MESSAGE_TRIES, &(first.id, tries))?;
    if tries < ANSWER_TRIES {
        return Ok(());
    }
    let reply = OwnerNote::reply(format!(
        "Sorry, I couldn't do anything with {}: {error}. Can you say it another way?",
        name_message(first)
    ));
    work.tools.tell_owner(answer_messages(reply, messages));
    for message in messages {
        store.finish_incoming(message.id)?;
    }

    Ok(())
}
