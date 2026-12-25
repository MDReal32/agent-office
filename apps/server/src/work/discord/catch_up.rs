use super::constants::{HISTORY_PAGE, SEEN_MESSAGE};
use super::discord_api::DiscordApi;
use super::snowflake_at::snowflake_at;
use super::take_message::take_message;
use crate::work::messages::send_error::SendError;
use crate::work::service::work_service::WorkService;

/// Takes what the owner wrote while the office wasn't connected. The first time there is nothing to
/// catch up with, and only the time is kept.
pub async fn catch_up(work: &WorkService, api: &DiscordApi) -> Result<(), SendError> {
    let direct_channel = api.direct_channel().await?.to_owned();
    for channel_id in std::iter::once(&direct_channel).chain(&api.settings.channel_id) {
        let key = format!("{SEEN_MESSAGE}{channel_id}");
        let store = &work.tools.store;
        let Some(mut seen) = store.value::<u64>(&key).map_err(as_unreachable)? else {
            store
                .set_value(&key, &snowflake_at(work.tools.clock.now()))
                .map_err(as_unreachable)?;
            continue;
        };
        loop {
            let messages = api.messages_after(channel_id, seen).await?;
            for message in &messages {
                take_message(work, &api.settings, message).map_err(as_unreachable)?;
                seen = seen.max(message.id.parse().unwrap_or_default());
            }
            store.set_value(&key, &seen).map_err(as_unreachable)?;
            if messages.len() < HISTORY_PAGE {
                break;
            }
        }
    }

    Ok(())
}

fn as_unreachable(error: rusqlite::Error) -> SendError {
    SendError::Unreachable(error.to_string())
}
