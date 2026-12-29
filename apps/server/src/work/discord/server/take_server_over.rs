use serde_json::json;

use super::channel_wish::ChannelWish;
use super::constants::{CATEGORY, SERVER_PLACES};
use super::find_other_channels::find_other_channels;
use super::office_mark::OfficeMark;
use super::prepare_channel::prepare_channel;
use super::read_places::read_places;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Takes the server over from another office: its channels move into a category named after it, with
/// all their messages, and its mark goes out of their topics. Nothing is deleted. Each move is
/// remembered as soon as it is made, so a broken try moves nothing twice. Answers the category's name.
pub async fn take_server_over(
    tools: &WorkTools,
    client: &DiscordClient,
    server_id: &str,
    office: &OfficeMark,
) -> Result<String, SendError> {
    let mut places = read_places(&tools.store, server_id)?;
    let channels = client.get(&format!("/guilds/{server_id}/channels")).await?;
    let others = find_other_channels(&channels, &places, office);
    if others.is_empty() {
        return Ok(office.name.clone());
    }
    let category = ChannelWish {
        kind: CATEGORY,
        name: &office.name,
        topic: "",
        known_id: None,
        taken: &[],
    };
    let category = prepare_channel(client, server_id, &channels, category).await?.id;
    for channel in others {
        let mut body = json!({ "parent_id": category });
        if let Some(topic) = &channel.unmarked_topic {
            body["topic"] = json!(topic);
        }
        match client.patch(&format!("/channels/{}", channel.id), &body).await {
            Ok(_) => places.moved_channels.push(channel.id.clone()),
            Err(SendError::Gone) => {}
            Err(error) => return Err(error),
        }
        places.forget(&channel.id);
        tools.store.set_value(SERVER_PLACES, &places)?;
    }
    tracing::info!(
        office = office.name,
        "moved another office's channels out of the way in the Discord server"
    );

    Ok(office.name.clone())
}
