use super::discord_check::DiscordCheck;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::read_text::read_text;
use crate::work::discord::send_error::SendError;
use crate::work::discord::server::permissions::{COORDINATOR_PERMISSIONS, MANAGER_PERMISSIONS};
use crate::work::discord::server::write_invitation::write_invitation;

/// Asks Discord who the two tokens belong to and whether both are in the server. Answers the reason
/// when Discord said neither.
pub async fn check_discord(address: &str, settings: &DiscordSettings) -> Result<DiscordCheck, String> {
    let bots = [
        (
            "coordinator",
            &settings.coordinator_token,
            &COORDINATOR_PERMISSIONS as &[_],
        ),
        ("manager", &settings.manager_token, &MANAGER_PERMISSIONS as &[_]),
    ];
    let mut ids = Vec::new();
    for (bot, token, permissions) in bots {
        let client = DiscordClient::new(reqwest::Client::new(), address, token);
        let me = match client.get("/users/@me").await {
            Ok(me) => me,
            Err(SendError::Forbidden(_)) => {
                return Ok(DiscordCheck::Refused(format!(
                    "Discord doesn't know the {bot}'s token. Check it and try again."
                )));
            }
            Err(error) => return Err(error.to_string()),
        };
        let id = read_text(&me, "id").map_err(|error| error.to_string())?;
        match client.get(&format!("/guilds/{}", settings.server_id)).await {
            Ok(_) => ids.push(id),
            Err(SendError::Forbidden(_)) => {
                return Ok(DiscordCheck::Refused(format!(
                    "The {bot} isn't in that server. Let it in, then try again: {}",
                    write_invitation(&id, permissions)
                )));
            }
            Err(error) => return Err(error.to_string()),
        }
    }
    if ids[0] == ids[1] {
        return Ok(DiscordCheck::Refused(
            "Both tokens belong to the same bot, and the office needs two.".to_owned(),
        ));
    }

    Ok(DiscordCheck::Accepted)
}
