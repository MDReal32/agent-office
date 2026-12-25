use super::constants::SEEN_MESSAGE;
use super::discord_message::DiscordMessage;
use super::discord_settings::DiscordSettings;
use crate::work::service::work_service::WorkService;

const NO_TEXT: &str = "I got a message without text. I read only text; in a channel, the bot also needs Discord's Message Content intent.";

/// Hands a message of the owner's to the office. Everybody else's is ignored without an answer.
pub fn take_message(work: &WorkService, settings: &DiscordSettings, message: &DiscordMessage) -> rusqlite::Result<()> {
    if !message.is_from_owner(settings) {
        return Ok(());
    }
    let key = format!("{SEEN_MESSAGE}{}", message.channel_id);
    let id: u64 = message.id.parse().unwrap_or_default();
    let seen: u64 = work.tools.store.value(&key)?.unwrap_or_default();
    if !message.content.trim().is_empty() {
        work.receive(&format!("discord-{}", message.id), &message.content)?;
    } else if id > seen {
        work.tools.tell_owner(NO_TEXT);
    }

    work.tools.store.set_value(&key, &id.max(seen))
}
