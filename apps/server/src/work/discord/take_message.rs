use super::discord_api::DiscordApi;
use super::discord_message::DiscordMessage;
use super::note_seen::note_seen;
use super::pictures::save_pictures::save_pictures;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::service::work_service::WorkService;

const NOTHING_TO_READ: &str =
    "I can't open that one, sorry. I read text and pictures, up to about 4 MB each. Can you write it?";

/// Hands a direct message of the owner's to the office. Everybody else's is ignored without an answer.
pub async fn take_message(work: &WorkService, api: &DiscordApi, message: &DiscordMessage) -> rusqlite::Result<()> {
    if !message.is_direct() || !message.is_from_owner(&api.settings) {
        return Ok(());
    }
    let tools = &work.tools;
    let pictures = save_pictures(&api.client, &tools.chat.images, &message.attachments).await;
    if !message.content.trim().is_empty() || !pictures.image_ids.is_empty() {
        let text = pictures.complete(&message.content);
        work.receive(&format!("discord-{}", message.id), &text, &pictures.image_ids)?;
        return note_seen(&tools.store, message).map(|_| ());
    }
    if note_seen(&tools.store, message)? {
        tools.tell_owner(OwnerNote::reply(NOTHING_TO_READ));
    }

    Ok(())
}
