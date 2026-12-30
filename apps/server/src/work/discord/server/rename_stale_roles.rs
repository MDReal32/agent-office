use serde_json::{Value, json};

use super::clean_report::CleanReport;
use super::is_stale_role::is_stale_role;
use super::keep_clean_changes::keep_clean_changes;
use super::renamed_role::RenamedRole;
use super::server_places::ServerPlaces;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::talk::speaker::Speaker;

/// Gives each role on record the name its colleague is called today, when it still has the one the
/// office gave it for who had it before. Only the name changes, so it stays the role the office calls
/// that colleague by. A rename Discord refuses goes into the report, and the rest goes on.
pub async fn rename_stale_roles(
    tools: &WorkTools,
    client: &DiscordClient,
    places: &ServerPlaces,
    roles: &Value,
    names: &[(Speaker, String)],
    report: &mut CleanReport,
) -> Result<(), SendError> {
    let stale = names.iter().filter_map(|(speaker, new_name)| {
        let id = places.roles.get(speaker.name())?;
        let role = roles
            .as_array()?
            .iter()
            .find(|role| is_stale_role(role, id, new_name))?;

        Some((id, role["name"].as_str()?, new_name))
    });
    for (id, old_name, new_name) in stale {
        let path = format!("/guilds/{}/roles/{id}", places.server_id);
        match client.patch(&path, &json!({ "name": new_name })).await {
            Ok(_) => {
                report.renamed_roles.push(RenamedRole {
                    old_name: old_name.to_owned(),
                    new_name: new_name.clone(),
                });
                keep_clean_changes(&tools.store, &places.server_id, report)?;
            }
            Err(SendError::Gone) => {}
            Err(error) => report.note_refusal(old_name, error)?,
        }
    }

    Ok(())
}
