use super::permission::Permission;
use super::permissions::ADMINISTRATOR;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;

/// Says in the log what a bot may not do in the server, though the office needs it to.
pub async fn check_permissions(
    bot: &str,
    client: &DiscordClient,
    server_id: &str,
    needed: &[Permission],
) -> Result<(), SendError> {
    let servers = client.get("/users/@me/guilds").await?;
    let server = servers
        .as_array()
        .and_then(|servers| servers.iter().find(|server| server["id"] == server_id))
        .ok_or_else(|| SendError::Forbidden(format!("the {bot} bot isn't in the server")))?;
    let allowed: u64 = server["permissions"]
        .as_str()
        .and_then(|permissions| permissions.parse().ok())
        .unwrap_or_default();
    if allowed & ADMINISTRATOR != 0 {
        tracing::info!(bot, "the bot is an administrator, which is more than it needs");
        return Ok(());
    }
    let missing: Vec<&str> = needed
        .iter()
        .filter(|permission| allowed & permission.bit == 0)
        .map(|permission| permission.name)
        .collect();
    if !missing.is_empty() {
        tracing::warn!(bot, ?missing, "the bot lacks permissions in the server");
    }

    Ok(())
}
