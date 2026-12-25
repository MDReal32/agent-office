use super::discord_api::DiscordApi;
use super::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::prepare_message::prepare_message;
use crate::work::owner::settle_message::settle_message;

/// Sends the owner the one message that is due, if there is one.
pub async fn send_due_message(tools: &WorkTools, api: &DiscordApi, connected_since: i64) -> Result<(), SendError> {
    let Some(message) = prepare_message(tools, connected_since)? else {
        return Ok(());
    };
    let channel_id = api.direct_channel().await?;
    let message_id = match api.send(channel_id, &message.nonce(), &message.text).await {
        Ok(message_id) => Some(message_id),
        Err(SendError::Refused(reason)) => {
            tracing::error!(reason, "a message for the owner was refused and is dropped");
            None
        }
        Err(error) => return Err(error),
    };

    Ok(settle_message(tools, &message, message_id.as_deref())?)
}
