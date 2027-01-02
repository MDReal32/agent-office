use super::channel_wish::ChannelWish;
use super::check_permissions::check_permissions;
use super::constants::{FORUM_CHANNEL, IDEAS_CHANNEL, IDEAS_TOPIC, SERVER_PLACES};
use super::mark_general::mark_general;
use super::permissions::BOT_PERMISSIONS;
use super::prepare_channel::prepare_channel;
use super::prepare_channels::prepare_channels;
use super::prepare_idea_tags::prepare_idea_tags;
use super::prepare_roles::prepare_roles;
use super::put_channels_away::put_channels_away;
use super::read_places::read_places;
use super::server_places::ServerPlaces;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Makes what is missing in the owner's server and leaves everything else alone. What the owner
/// renamed or moved is found by its id. Each thing is remembered as soon as it is made, so a broken
/// try makes nothing twice. The `general` channel's topic gets the office's mark. The ideas' forum is
/// only once it has its tags, since ideas are posted from then on, and is found by its name until then.
/// What another office left and was moved out of the way is never taken, whatever its name.
pub async fn prepare_server(
    tools: &WorkTools,
    client: &DiscordClient,
    server_id: &str,
) -> Result<ServerPlaces, SendError> {
    check_permissions(client, server_id, &BOT_PERMISSIONS).await?;
    let store = &tools.store;
    let mut places = read_places(store, server_id)?;
    let channels = client.get(&format!("/guilds/{server_id}/channels")).await?;

    put_channels_away(tools, client, &channels, &mut places).await?;
    prepare_channels(tools, client, &channels, &mut places).await?;
    if let Some(general) = &places.general_channel {
        mark_general(tools, client, &channels, general).await?;
    }

    let ideas = ChannelWish {
        kind: FORUM_CHANNEL,
        name: IDEAS_CHANNEL,
        topic: IDEAS_TOPIC,
        known_id: places.ideas_channel.as_deref(),
        taken: &places.taken_channels(),
    };
    let ideas = prepare_channel(client, server_id, &channels, ideas).await?;
    prepare_idea_tags(client, &ideas, tools.projects().configs.keys()).await?;
    places.ideas_channel = Some(ideas.id.clone());
    store.set_value(SERVER_PLACES, &places)?;

    prepare_roles(tools, client, &mut places).await?;

    Ok(places)
}
