use super::answer_clean_request::answer_clean_request;
use super::clean_ending::CleanEnding;
use super::held_server::HeldServer;
use super::office_mark::OfficeMark;
use super::read_clean_request::read_clean_request;
use super::read_invitation::read_invitation;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Keeps the bot off the server: nothing waits for Discord any more, and the owner's answers about the
/// server are understood. A clean the owner asked for before the bot knew to keep off isn't done or
/// gone on with, and they hear why where they asked, with what it changed before. A wish for another
/// server ends as one for another server, since what its clean changed isn't in this one.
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
    if let Some(request) = read_clean_request(&tools.store)? {
        let ending = if request.server_id == server_id {
            CleanEnding::Held
        } else {
            CleanEnding::OtherServer
        };
        answer_clean_request(tools, request, ending);
    }

    Ok(())
}
