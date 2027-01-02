use super::constants::NOTHING_TO_READ;
use super::discord_message::DiscordMessage;
use super::pictures::saved_pictures::SavedPictures;
use super::server::server_places::ServerPlaces;
use super::tasks::read_cards::read_cards;
use super::threads::name_tags::name_tags;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::owner::owner_place::OwnerPlace;
use crate::work::service::work_service::WorkService;
use crate::work::talk::speaker::Speaker;

/// Hands the office what the owner wrote in one of the channels where they talk with the coordinator.
/// A reply to a task's message says which task it is about, and calling the bot by its name says nothing
/// more than writing there does.
pub fn hear_message(
    work: &WorkService,
    places: &ServerPlaces,
    place: OwnerPlace,
    message: &DiscordMessage,
    pictures: &SavedPictures,
) -> rusqlite::Result<()> {
    let store = &work.tools.store;
    let (text, _) = name_tags(message, places);
    let call = format!("@{}", Speaker::Coordinator.name());
    let text = text.trim();
    let text = text
        .strip_prefix(&call)
        .map_or(text, |rest| rest.trim_start_matches([',', ':', ' ', '\n']));
    if text.is_empty() && pictures.image_ids.is_empty() {
        work.tools.tell_owner(OwnerNote {
            place,
            ..OwnerNote::reply(NOTHING_TO_READ)
        });
        return Ok(());
    }
    let book = read_cards(store, &places.server_id)?;
    let feature = match message.replies_to().and_then(|id| book.feature_of(id)) {
        Some(id) => store.feature(id)?,
        None => None,
    };
    let about = feature
        .map(|feature| format!("About #{} “{}”: ", feature.id, feature.title))
        .unwrap_or_default();
    let text = format!("{about}{}", pictures.complete(text));

    work.receive(&format!("discord-{}", message.id), &place, &text, &pictures.image_ids)
}
