use super::discord_check::DiscordCheck;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::read_text::read_text;
use crate::work::discord::send_error::SendError;
use crate::work::discord::server::permissions::BOT_PERMISSIONS;
use crate::work::discord::server::write_invitation::write_invitation;

/// Asks Discord whose token it is and whether that bot is in the server. Answers the reason when Discord
/// said neither.
pub async fn check_discord(address: &str, settings: &DiscordSettings) -> Result<DiscordCheck, String> {
    let client = DiscordClient::new(reqwest::Client::new(), address, &settings.coordinator_token);
    let me = match client.get("/users/@me").await {
        Ok(me) => me,
        Err(SendError::Forbidden(_)) => {
            return Ok(DiscordCheck::Refused(
                "Discord doesn't know the bot's token. Check it and try again.".to_owned(),
            ));
        }
        Err(error) => return Err(error.to_string()),
    };
    let id = read_text(&me, "id").map_err(|error| error.to_string())?;

    match client.get(&format!("/guilds/{}", settings.server_id)).await {
        Ok(_) => Ok(DiscordCheck::Accepted),
        Err(SendError::Forbidden(_)) => Ok(DiscordCheck::Refused(format!(
            "The bot isn't in that server. Let it in, then try again: {}",
            write_invitation(&id, &BOT_PERMISSIONS)
        ))),
        Err(error) => Err(error.to_string()),
    }
}
