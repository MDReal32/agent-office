use super::discord_message::DiscordMessage;
use super::note_seen::note_seen;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::service::work_service::WorkService;

const NO_TEXT: &str = "That one came without text, and I can only read text here. Can you write it?";

/// Hands a direct message of the owner's to the office. Everybody else's is ignored without an answer.
pub fn take_message(work: &WorkService, settings: &DiscordSettings, message: &DiscordMessage) -> rusqlite::Result<()> {
    if !message.is_direct() || !message.is_from_owner(settings) {
        return Ok(());
    }
    if !message.content.trim().is_empty() {
        work.receive(&format!("discord-{}", message.id), &message.content, &[])?;
        return note_seen(&work.tools.store, message).map(|_| ());
    }
    if note_seen(&work.tools.store, message)? {
        work.tools.tell_owner(OwnerNote::reply(NO_TEXT));
    }

    Ok(())
}
