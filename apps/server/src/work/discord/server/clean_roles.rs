use super::clean_report::CleanReport;
use super::delete_stray_roles::delete_stray_roles;
use super::name_roles::name_roles;
use super::rename_stale_roles::rename_stale_roles;
use super::server_places::ServerPlaces;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Puts the colleagues' roles right in a clean. A role on record that is still named for who had it
/// before gets the name of today, and the bare roles named for colleagues that the office has no record
/// of are deleted. While a repository of the home can't be read, nobody knows who is called what, and
/// no role is touched.
pub async fn clean_roles(
    tools: &WorkTools,
    client: &DiscordClient,
    places: &ServerPlaces,
    report: &mut CleanReport,
) -> Result<(), SendError> {
    if !tools.projects().are_all {
        return Ok(());
    }
    let names = name_roles(&tools.config.agents, &tools.floor_plan.current());
    let roles = client.get(&format!("/guilds/{}/roles", places.server_id)).await?;
    rename_stale_roles(tools, client, places, &roles, &names, report).await?;
    let names = names.map(|(_, name)| name);

    delete_stray_roles(tools, client, places, &roles, &names, report).await
}
