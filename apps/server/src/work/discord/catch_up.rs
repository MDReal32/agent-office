use super::constants::{HISTORY_PAGE, SEEN_MESSAGE};
use super::discord_api::DiscordApi;
use super::owner_channel::OwnerChannel;
use super::send_error::SendError;
use super::server::read_places::read_places;
use super::snowflake_at::snowflake_at;
use super::take_message::take_message;
use super::threads::take_word::take_word;
use crate::work::service::work_service::WorkService;

/// Takes what the owner wrote to the coordinator while the office wasn't connected, in direct messages
/// and in the channels.
pub async fn catch_up(work: &WorkService, api: &DiscordApi) -> Result<(), SendError> {
    let direct = OwnerChannel {
        id: api.direct_channel().await?.to_owned(),
        is_direct: true,
    };
    read_channel(work, api, &direct).await?;
    let places = read_places(&work.tools.store, &api.settings.server_id)?;
    for id in places.open_channels() {
        let channel = OwnerChannel {
            id: id.to_owned(),
            is_direct: false,
        };
        match read_channel(work, api, &channel).await {
            Err(SendError::Gone) => tracing::warn!("a channel to catch up with was deleted in Discord"),
            read => read?,
        }
    }

    Ok(())
}

/// The first time there is nothing to catch up with, and only the time is kept.
async fn read_channel(work: &WorkService, api: &DiscordApi, channel: &OwnerChannel) -> Result<(), SendError> {
    let key = format!("{SEEN_MESSAGE}{}", channel.id);
    let store = &work.tools.store;
    let Some(mut seen) = store.value::<u64>(&key)? else {
        return Ok(store.set_value(&key, &snowflake_at(work.tools.clock.now()))?);
    };
    loop {
        let messages = api.messages_after(&channel.id, seen).await?;
        for message in &messages {
            if channel.is_direct {
                take_message(work, api, message).await?;
            } else {
                take_word(&work.tools, &api.settings, message)?;
            }
            seen = seen.max(message.id.parse().unwrap_or_default());
        }
        store.set_value(&key, &seen)?;
        if messages.len() < HISTORY_PAGE {
            return Ok(());
        }
    }
}
