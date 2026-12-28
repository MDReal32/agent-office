use serde_json::Value;

use crate::work::discord::discord_api::DiscordApi;
use crate::work::discord::send_error::SendError;

/// The ideas' forum as it is now, with its tags.
pub async fn read_forum(api: &DiscordApi, forum_id: &str) -> Result<Value, SendError> {
    match api.client.get(&format!("/channels/{forum_id}")).await {
        Err(SendError::Gone) => Err(SendError::Forbidden("the ideas channel was deleted".to_owned())),
        forum => forum,
    }
}
