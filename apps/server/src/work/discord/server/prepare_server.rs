use super::channel_wish::ChannelWish;
use super::check_permissions::check_permissions;
use super::constants::{
    FORUM_CHANNEL, IDEAS_CHANNEL, IDEAS_TOPIC, SERVER_PLACES, TASKS_CHANNEL, TASKS_TOPIC, TEXT_CHANNEL,
};
use super::permissions::MANAGER_PERMISSIONS;
use super::prepare_channel::prepare_channel;
use super::prepare_idea_tags::prepare_idea_tags;
use super::prepare_roles::prepare_roles;
use super::prepare_webhook::prepare_webhook;
use super::server_places::ServerPlaces;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Makes what is missing in the owner's server and leaves everything else alone. What the owner
/// renamed or moved is found by its id. Each thing is remembered as soon as it is made, so a broken
/// try makes nothing twice.
pub async fn prepare_server(
    tools: &WorkTools,
    client: &DiscordClient,
    server_id: &str,
) -> Result<ServerPlaces, SendError> {
    check_permissions("manager", client, server_id, &MANAGER_PERMISSIONS).await?;
    let store = &tools.store;
    let mut places = store
        .value::<ServerPlaces>(SERVER_PLACES)?
        .filter(|places| places.server_id == server_id)
        .unwrap_or_else(|| ServerPlaces {
            server_id: server_id.to_owned(),
            ..ServerPlaces::default()
        });
    let channels = client.get(&format!("/guilds/{server_id}/channels")).await?;

    let tasks = ChannelWish {
        kind: TEXT_CHANNEL,
        name: TASKS_CHANNEL,
        topic: TASKS_TOPIC,
        known_id: places.tasks_channel.as_deref(),
    };
    let tasks = prepare_channel(client, server_id, &channels, tasks).await?;
    places.tasks_channel = Some(tasks.id.clone());
    store.set_value(SERVER_PLACES, &places)?;
    prepare_webhook(client, &tasks.id).await?;

    let ideas = ChannelWish {
        kind: FORUM_CHANNEL,
        name: IDEAS_CHANNEL,
        topic: IDEAS_TOPIC,
        known_id: places.ideas_channel.as_deref(),
    };
    let ideas = prepare_channel(client, server_id, &channels, ideas).await?;
    places.ideas_channel = Some(ideas.id.clone());
    store.set_value(SERVER_PLACES, &places)?;
    prepare_idea_tags(client, &ideas).await?;

    prepare_roles(tools, client, &mut places).await?;

    Ok(places)
}
