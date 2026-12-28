use super::discord_api::DiscordApi;
use super::owner_channel::OwnerChannel;
use super::send_error::SendError;
use super::server::read_places::read_places;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_place::OwnerPlace;

/// The channel for what is said in `place`. Without one in the server it is the owner's direct messages,
/// so nothing gets lost.
pub async fn find_channel(tools: &WorkTools, api: &DiscordApi, place: &OwnerPlace) -> Result<OwnerChannel, SendError> {
    let places = read_places(&tools.store, &api.settings.server_id)?;
    if let Some(id) = places.channel_of(place) {
        return Ok(OwnerChannel {
            id: id.to_owned(),
            is_direct: false,
        });
    }

    Ok(OwnerChannel {
        id: api.direct_channel().await?.to_owned(),
        is_direct: true,
    })
}
