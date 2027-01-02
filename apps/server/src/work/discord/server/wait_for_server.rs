use super::constants::PREPARE_RETRY;
use super::find_way_in::find_way_in;
use super::server_way::ServerWay;
use super::take_server_over::take_server_over;
use super::wait_to_retry::wait_to_retry;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_note::OwnerNote;

/// Waits until the bot may start on the server. On one another office uses, that is once the owner
/// said “continue here” and that office's channels are out of the way. The owner hears where they went,
/// or what Discord refused the first time it refused. Tries again while Discord can't be read or
/// refuses, and at once when the owner answers anew.
pub async fn wait_for_server(tools: &WorkTools, client: &DiscordClient, server_id: &str) {
    let answered = &tools.server_hold.answered;
    let mut retry = PREPARE_RETRY;
    let mut is_refusal_told = false;
    loop {
        let error = match find_way_in(tools, client, server_id).await {
            Ok(ServerWay::Open) => break,
            Ok(ServerWay::HeldBack) => {
                answered.notified().await;
                retry = PREPARE_RETRY;
                is_refusal_told = false;
                continue;
            }
            Ok(ServerWay::TakeOver(office)) => match take_server_over(tools, client, server_id, &office).await {
                Ok(category) => {
                    tools.tell_owner(OwnerNote::reply(format!(
                        "The channels of the office “{}” are in the category “{category}” now, with all their messages. I'm making my own beside them.",
                        office.name
                    )));
                    break;
                }
                Err(error) if is_refusal_told || matches!(error, SendError::NotBefore { .. }) => error,
                Err(error) => {
                    tools.tell_owner(OwnerNote::reply(format!(
                        "I couldn't move the channels of the office “{}” yet: {error}. I'll keep trying by myself.",
                        office.name
                    )));
                    is_refusal_told = true;
                    error
                }
            },
            Err(error) => error,
        };
        let wait = wait_to_retry(&error, &mut retry);
        tracing::warn!(%error, ?wait, "the bot can't start on the Discord server yet");
        tokio::select! {
            () = tokio::time::sleep(wait) => {}
            () = answered.notified() => {
                retry = PREPARE_RETRY;
                is_refusal_told = false;
            }
        }
    }
    tools.server_hold.release();
    tools.chat.join_discord(server_id);
}
