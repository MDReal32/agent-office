use serde_json::Value;

use super::discord_client::DiscordClient;
use super::send_error::SendError;

/// The ids of a channel's threads of this name that aren't put away, the newest first.
pub async fn list_threads_named(
    client: &DiscordClient,
    server_id: &str,
    channel_id: &str,
    name: &str,
) -> Result<Vec<String>, SendError> {
    let answer = client.get(&format!("/guilds/{server_id}/threads/active")).await?;
    let id_of = |thread: &Value| thread["id"].as_str().and_then(|id| id.parse::<u64>().ok());
    let mut ids: Vec<u64> = answer["threads"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|thread| thread["parent_id"] == channel_id && thread["name"] == name)
        .filter_map(id_of)
        .collect();
    ids.sort_unstable_by(|one, other| other.cmp(one));

    Ok(ids.into_iter().map(|id| id.to_string()).collect())
}
