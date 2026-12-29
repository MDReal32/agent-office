use super::held_server::HeldServer;
use super::office_mark::OfficeMark;
use super::read_invitation::read_invitation;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Keeps the bot off the server: nothing waits for Discord any more, and the owner's answers about the
/// server are understood.
pub async fn stay_off(
    tools: &WorkTools,
    client: &DiscordClient,
    server_id: &str,
    office: &OfficeMark,
) -> Result<(), SendError> {
    let invitation = read_invitation(client).await?;
    tools.chat.leave_discord();
    tools.server_hold.hold(HeldServer {
        server_id: server_id.to_owned(),
        office: office.clone(),
        invitation,
    });

    Ok(())
}
