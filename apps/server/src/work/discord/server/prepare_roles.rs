use serde_json::{Value, json};

use super::constants::{NO_PERMISSIONS, SERVER_PLACES};
use super::name_roles::name_roles;
use super::server_places::ServerPlaces;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::read_text::read_text;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Gives every colleague a role without any rights, so the agents and the owner can call each
/// other with an @. Nobody holds it, so calling it makes no sound.
pub async fn prepare_roles(
    tools: &WorkTools,
    client: &DiscordClient,
    places: &mut ServerPlaces,
) -> Result<(), SendError> {
    let path = format!("/guilds/{}/roles", places.server_id);
    let roles = client.get(&path).await?;
    let roles: Vec<&Value> = roles.as_array().into_iter().flatten().collect();
    for (speaker, name) in name_roles(&tools.config.agents, &tools.floor_plan.current()) {
        let known = places.roles.get(speaker.name());
        let is_kept = |role: &&&Value| {
            role["id"]
                .as_str()
                .is_some_and(|id| known.is_some_and(|known| known == id))
        };
        let is_named = |role: &&&Value| role["name"] == name.as_str() && role["managed"] != true;
        let role = match roles.iter().find(is_kept).or_else(|| roles.iter().find(is_named)) {
            Some(role) => read_text(role, "id")?,
            None => {
                let body = json!({ "name": name, "permissions": NO_PERMISSIONS, "mentionable": true });
                let role = client.post(&path, &body).await?;
                tracing::info!(role = name, "made a role in the Discord server");

                read_text(&role, "id")?
            }
        };
        places.roles.insert(speaker.name().to_owned(), role);
        tools.store.set_value(SERVER_PLACES, places)?;
    }

    Ok(())
}
