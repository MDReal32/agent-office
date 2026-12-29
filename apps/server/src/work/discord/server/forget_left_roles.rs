use serde_json::Value;

use super::clean_report::CleanReport;
use super::constants::{NO_PERMISSIONS, SERVER_PLACES};
use super::name_roles::name_roles;
use super::server_places::ServerPlaces;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Forgets the roles the office made for colleagues who left, and deletes those that still have no
/// rights and that no integration manages. While a repository of the home can't be read, nobody knows
/// who left, and nothing happens. A role the office didn't make is never touched.
pub async fn forget_left_roles(
    tools: &WorkTools,
    client: &DiscordClient,
    places: &mut ServerPlaces,
    report: &mut CleanReport,
) -> Result<(), SendError> {
    if !tools.knows_all_projects {
        return Ok(());
    }
    let colleagues = name_roles(&tools.config.agents, &tools.floor_plan.current()).map(|(speaker, _)| speaker.name());
    let left: Vec<(String, String)> = places
        .roles
        .iter()
        .filter(|(speaker, _)| !colleagues.contains(&speaker.as_str()))
        .map(|(speaker, role)| (speaker.clone(), role.clone()))
        .collect();
    if left.is_empty() {
        return Ok(());
    }

    let path = format!("/guilds/{}/roles", places.server_id);
    let roles = client.get(&path).await?;
    let is_bare = |role: &&Value| role["permissions"] == NO_PERMISSIONS && role["managed"] != true;
    for (speaker, role_id) in left {
        let role = roles
            .as_array()
            .into_iter()
            .flatten()
            .find(|role| role["id"] == role_id);
        if let Some(role) = role.filter(is_bare) {
            let name = role["name"].as_str().unwrap_or(&role_id).to_owned();
            match client.delete(&format!("{path}/{role_id}")).await {
                Ok(_) => report.deleted_roles.push(name),
                Err(SendError::Gone) => {}
                Err(error) => report.note_refusal(&name, error)?,
            }
        }
        places.roles.shift_remove(&speaker);
        tools.store.set_value(SERVER_PLACES, places)?;
    }

    Ok(())
}
