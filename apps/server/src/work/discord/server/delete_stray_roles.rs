use super::clean_report::CleanReport;
use super::is_stray_role::is_stray_role;
use super::keep_clean_changes::keep_clean_changes;
use super::name_roles::name_roles;
use super::server_places::ServerPlaces;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::read_text::read_text;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Deletes each role that looks and is named like one the office makes for a colleague, while the office
/// has no record of it and no colleague is called by its name today. Discord doesn't say who made a
/// role, so an owner's role of exactly that shape and name goes too. The roles on record stay as they
/// are, and while a repository of the home can't be read, nobody knows who is called what, and no role
/// is touched.
pub async fn delete_stray_roles(
    tools: &WorkTools,
    client: &DiscordClient,
    places: &ServerPlaces,
    report: &mut CleanReport,
) -> Result<(), SendError> {
    if !tools.projects().are_all {
        return Ok(());
    }
    let names = name_roles(&tools.config.agents, &tools.floor_plan.current()).map(|(_, name)| name);
    let path = format!("/guilds/{}/roles", places.server_id);
    let roles = client.get(&path).await?;
    let stray = roles
        .as_array()
        .into_iter()
        .flatten()
        .filter(|role| is_stray_role(role, places, &names));
    for role in stray {
        let id = read_text(role, "id")?;
        let name = read_text(role, "name")?;
        match client.delete(&format!("{path}/{id}")).await {
            Ok(_) => {
                report.deleted_roles.push(name);
                keep_clean_changes(&tools.store, &places.server_id, report)?;
            }
            Err(SendError::Gone) => {}
            Err(error) => report.note_refusal(&name, error)?,
        }
    }

    Ok(())
}
