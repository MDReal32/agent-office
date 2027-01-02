use serde_json::{Value, json};

use super::channel_wish::ChannelWish;
use super::constants::{ARCHIVE_CATEGORY, CATEGORY, SERVER_PLACES};
use super::prepare_channel::prepare_channel;
use super::server_places::ServerPlaces;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Moves the channels of projects the office no longer has into a category of their own, with everything
/// in them, and brings a project's channel back with the project. While a repository of the home can't be
/// read, nobody knows which projects are gone, and nothing moves.
pub async fn put_channels_away(
    tools: &WorkTools,
    client: &DiscordClient,
    channels: &Value,
    places: &mut ServerPlaces,
) -> Result<(), SendError> {
    let known = tools.projects();
    let is_known = |project: &String| known.configs.contains_key(project);
    let back: Vec<String> = places
        .put_away
        .iter()
        .filter(|project| is_known(project))
        .cloned()
        .collect();
    for project in back {
        move_channel(client, places, &project, &Value::Null).await?;
        places.put_away.retain(|other| *other != project);
        tools.store.set_value(SERVER_PLACES, places)?;
    }
    if !known.are_all {
        return Ok(());
    }

    let gone: Vec<String> = places
        .project_channels
        .keys()
        .filter(|project| !is_known(project) && !places.put_away.contains(project))
        .cloned()
        .collect();
    if gone.is_empty() {
        return Ok(());
    }
    let archive = ChannelWish {
        kind: CATEGORY,
        name: ARCHIVE_CATEGORY,
        topic: "",
        known_id: places.archive.as_deref(),
        taken: &[],
    };
    let archive = prepare_channel(client, &places.server_id, channels, archive).await?.id;
    places.archive = Some(archive.clone());
    for project in gone {
        move_channel(client, places, &project, &json!(archive)).await?;
        places.put_away.push(project);
        tools.store.set_value(SERVER_PLACES, places)?;
    }

    Ok(())
}

async fn move_channel(
    client: &DiscordClient,
    places: &mut ServerPlaces,
    project: &str,
    category: &Value,
) -> Result<(), SendError> {
    let Some(channel_id) = places.project_channels.get(project) else {
        return Ok(());
    };
    let body = json!({ "parent_id": category });
    match client.patch(&format!("/channels/{channel_id}"), &body).await {
        Ok(_) => Ok(()),
        Err(SendError::Gone) => {
            places.project_channels.shift_remove(project);
            Ok(())
        }
        Err(error) => Err(error),
    }
}
