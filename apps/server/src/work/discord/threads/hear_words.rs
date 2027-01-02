use super::constants::{HIDDEN_WORD_REMINDER, OWNER_WORDS, TOLD_OF_HIDDEN_WORDS};
use super::find_place_of_word::find_place_of_word;
use super::hear_word::hear_word;
use crate::work::discord::discord_api::DiscordApi;
use crate::work::discord::discord_message::DiscordMessage;
use crate::work::discord::hear_message::hear_message;
use crate::work::discord::ideas::hear_comment::hear_comment;
use crate::work::discord::pictures::save_pictures::save_pictures;
use crate::work::discord::send_error::SendError;
use crate::work::discord::server::read_places::read_places;
use crate::work::discord::server::server_places::ServerPlaces;
use crate::work::flow::step_error::StepError;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::service::work_service::WorkService;

const HIDDEN_WORD: &str = "You wrote something, but Discord hides that text from me. Tag me in it or send it to me in a direct message, then I can read it. To fix it for good, turn on “Message Content Intent” for my bot in Discord's developer portal.";

const WORD_WITHOUT_TEXT: &str = "What you sent in a task's thread or under an idea has no text, and there I need some. Add a line, or send it in the project's channel.";

/// Goes by everything the owner wrote in the server, the oldest first. A word stays until that worked.
pub async fn hear_words(work: &WorkService, api: &DiscordApi) -> Result<(), SendError> {
    let store = &work.tools.store;
    while let Some(word) = store
        .value::<Vec<DiscordMessage>>(OWNER_WORDS)?
        .and_then(|words| words.into_iter().next())
    {
        let places = read_places(store, &api.settings.server_id)?;
        let talk = places.place_of(&word.channel_id);
        match read_word(api, &word).await {
            Ok(word) if word.content.trim().is_empty() && word.attachments.is_empty() => {
                tell_of_hidden_word(work, &places, &word)?;
            }
            Ok(word) if talk.is_none() && word.content.trim().is_empty() => work.tools.tell_owner(OwnerNote {
                place: find_place_of_word(&work.tools, &places, &word.channel_id)?,
                ..OwnerNote::reply(WORD_WITHOUT_TEXT)
            }),
            Ok(word) => hear(work, api, &places, &word)
                .await
                .map_err(|error| SendError::Unreachable(error.to_string()))?,
            Err(SendError::Gone) => {}
            Err(error) => return Err(error),
        }
        let mut words: Vec<DiscordMessage> = store.value(OWNER_WORDS)?.unwrap_or_default();
        words.retain(|left| left.id != word.id);
        store.set_value(OWNER_WORDS, &words)?;
    }

    Ok(())
}

async fn hear(
    work: &WorkService,
    api: &DiscordApi,
    places: &ServerPlaces,
    word: &DiscordMessage,
) -> Result<(), StepError> {
    let pictures = save_pictures(&api.client, &work.tools.chat.images, &word.attachments).await;
    if let Some(place) = places.place_of(&word.channel_id) {
        return Ok(hear_message(work, places, place, word, &pictures)?);
    }
    match work.tools.ideas.store.idea_of_post(&word.channel_id)? {
        Some(idea) => hear_comment(work, &idea, word, &pictures),
        None => hear_word(work, word, &pictures).await,
    }
}

/// The gateway leaves the text out for a bot that didn't ask for it, while Discord's REST routes give it
/// as soon as the owner allows it to the bot.
async fn read_word(api: &DiscordApi, word: &DiscordMessage) -> Result<DiscordMessage, SendError> {
    if !word.content.trim().is_empty() {
        return Ok(word.clone());
    }
    let path = format!("/channels/{}/messages/{}", word.channel_id, word.id);

    serde_json::from_value(api.client.get(&path).await?).map_err(|error| SendError::Unreachable(error.to_string()))
}

fn tell_of_hidden_word(work: &WorkService, places: &ServerPlaces, word: &DiscordMessage) -> rusqlite::Result<()> {
    let tools = &work.tools;
    let now = tools.clock.now();
    let told: Option<i64> = tools.store.value(TOLD_OF_HIDDEN_WORDS)?;
    if told.is_some_and(|told| now - told < HIDDEN_WORD_REMINDER) {
        return Ok(());
    }
    tools.tell_owner(OwnerNote {
        place: find_place_of_word(tools, places, &word.channel_id)?,
        ..OwnerNote::reply(HIDDEN_WORD)
    });

    tools.store.set_value(TOLD_OF_HIDDEN_WORDS, &now)
}
