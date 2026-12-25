use serde_json::json;

use super::constants::{APPROVED_TAG, REJECTED_TAG};
use super::server_channel::ServerChannel;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;

/// Adds the tags that say what became of an idea, beside the owner's own.
pub async fn prepare_idea_tags(client: &DiscordClient, ideas: &ServerChannel) -> Result<(), SendError> {
    let mut tags = ideas.tags.clone();
    for (name, emoji) in [(APPROVED_TAG, "✅"), (REJECTED_TAG, "❌")] {
        if !tags.iter().any(|tag| tag["name"] == name) {
            tags.push(json!({ "name": name, "moderated": true, "emoji_name": emoji }));
        }
    }
    if tags.len() == ideas.tags.len() {
        return Ok(());
    }
    let body = json!({ "available_tags": tags });

    client
        .patch(&format!("/channels/{}", ideas.id), &body)
        .await
        .map(|_| ())
}
