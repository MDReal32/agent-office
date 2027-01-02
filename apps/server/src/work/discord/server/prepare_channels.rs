use serde_json::Value;

use super::channel_wish::ChannelWish;
use super::constants::{GENERAL_CHANNEL, GENERAL_TOPIC, SERVER_PLACES, TEXT_CHANNEL};
use super::name_channel::name_channel;
use super::prepare_channel::prepare_channel;
use super::server_places::ServerPlaces;
use crate::work::discord::constants::SEEN_MESSAGE;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::discord::snowflake_at::snowflake_at;
use crate::work::flow::work_tools::WorkTools;

/// Finds or makes the channels the owner and the coordinator talk in: one for the office, and one for
/// each project. What was written in them before isn't for the office.
pub async fn prepare_channels(
    tools: &WorkTools,
    client: &DiscordClient,
    channels: &Value,
    places: &mut ServerPlaces,
) -> Result<(), SendError> {
    let general = ChannelWish {
        kind: TEXT_CHANNEL,
        name: GENERAL_CHANNEL,
        topic: GENERAL_TOPIC,
        known_id: places.general_channel.as_deref(),
        taken: &places.taken_channels(),
    };
    let general = prepare_channel(client, &places.server_id, channels, general).await?.id;
    start_reading(tools, &general)?;
    places.general_channel = Some(general);
    tools.store.set_value(SERVER_PLACES, places)?;

    for project in tools.projects().configs.keys() {
        let wish = ChannelWish {
            kind: TEXT_CHANNEL,
            name: &name_channel(project),
            topic: &format!(
                "You and the coordinator, only about {project}. Each task has a message, and the agents talk in its thread."
            ),
            known_id: places.project_channels.get(project).map(String::as_str),
            taken: &places.taken_channels(),
        };
        let channel = prepare_channel(client, &places.server_id, channels, wish).await?.id;
        start_reading(tools, &channel)?;
        places.project_channels.insert(project.clone(), channel);
        tools.store.set_value(SERVER_PLACES, places)?;
    }

    Ok(())
}

fn start_reading(tools: &WorkTools, channel_id: &str) -> rusqlite::Result<()> {
    let key = format!("{SEEN_MESSAGE}{channel_id}");
    if tools.store.value::<u64>(&key)?.is_some() {
        return Ok(());
    }

    tools.store.set_value(&key, &snowflake_at(tools.clock.now()))
}
