use serde_json::Value;

use super::clean_report::CleanReport;
use super::is_stray_role::is_stray_role;
use super::keep_clean_changes::keep_clean_changes;
use super::server_places::ServerPlaces;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::read_text::read_text;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Deletes each role that looks and is named like one the office makes for a colleague, while the office
/// has no record of it and no colleague is called by its name today. Discord doesn't say who made a
/// role, so an owner's role of exactly that shape and name goes too. The roles on record are never
/// deleted.
pub async fn delete_stray_roles(
    tools: &WorkTools,
    client: &DiscordClient,
    places: &ServerPlaces,
    roles: &Value,
    names: &[String],
    report: &mut CleanReport,
) -> Result<(), SendError> {
    let stray = roles
        .as_array()
        .into_iter()
        .flatten()
        .filter(|role| is_stray_role(role, places, names));
    for role in stray {
        let id = read_text(role, "id")?;
        let name = read_text(role, "name")?;
        let path = format!("/guilds/{}/roles/{id}", places.server_id);
        match client.delete(&path).await {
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
