use super::hold_back::hold_back;
use super::read_server_answer::read_server_answer;
use super::read_server_user::read_server_user;
use super::server_choice::ServerChoice;
use super::server_user::ServerUser;
use super::server_way::ServerWay;
use super::stay_off::stay_off;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Reads once what the bot may do about the server. After “new server” or “not this server” it stays
/// off without a look. Otherwise a server another office uses is taken over when the owner said so
/// about that office, and else held back with one question to the owner. The bot keeps off the server
/// in both cases until it may start.
pub async fn find_way_in(tools: &WorkTools, client: &DiscordClient, server_id: &str) -> Result<ServerWay, SendError> {
    let answer = read_server_answer(&tools.store, server_id)?;
    if let Some(answer) = answer
        .as_ref()
        .filter(|answer| answer.choice != ServerChoice::ContinueHere)
    {
        stay_off(tools, client, server_id, &answer.office).await?;
        return Ok(ServerWay::HeldBack);
    }
    let ServerUser::Other { server_name, office } = read_server_user(tools, client, server_id).await? else {
        return Ok(ServerWay::Open);
    };
    if answer.is_some_and(|answer| answer.holds_against(&office)) {
        stay_off(tools, client, server_id, &office).await?;
        return Ok(ServerWay::TakeOver(office));
    }
    hold_back(tools, client, server_id, &server_name, &office).await?;

    Ok(ServerWay::HeldBack)
}
