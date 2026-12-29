use super::permissions::BOT_PERMISSIONS;
use super::write_invitation::write_invitation;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::read_text::read_text;
use crate::work::discord::send_error::SendError;

/// The address where the owner lets this bot into a server, with no more than it needs. The bot's own
/// id is its application's.
pub async fn read_invitation(client: &DiscordClient) -> Result<String, SendError> {
    let id = read_text(&client.get("/users/@me").await?, "id")?;

    Ok(write_invitation(&id, &BOT_PERMISSIONS))
}
