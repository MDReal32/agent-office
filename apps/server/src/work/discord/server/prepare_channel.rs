use serde_json::{Value, json};

use super::channel_wish::ChannelWish;
use super::server_channel::ServerChannel;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::read_text::read_text;
use crate::work::discord::send_error::SendError;

/// The channel as it is in the server, by its id or else its name, or a new one.
pub async fn prepare_channel(
    client: &DiscordClient,
    server_id: &str,
    channels: &Value,
    wish: ChannelWish<'_>,
) -> Result<ServerChannel, SendError> {
    let same_kind: Vec<&Value> = channels
        .as_array()
        .into_iter()
        .flatten()
        .filter(|channel| channel["type"] == wish.kind)
        .collect();
    let found = same_kind
        .iter()
        .find(|channel| channel["id"].as_str().is_some_and(|id| wish.known_id == Some(id)))
        .or_else(|| {
            same_kind.iter().find(|channel| {
                let is_taken = channel["id"]
                    .as_str()
                    .is_some_and(|id| wish.taken.iter().any(|taken| taken == id));

                channel["name"] == wish.name && !is_taken
            })
        });
    let channel = match found {
        Some(channel) => (*channel).clone(),
        None => {
            let mut body = json!({ "name": wish.name, "type": wish.kind });
            if !wish.topic.is_empty() {
                body["topic"] = json!(wish.topic);
            }
            let channel = client.post(&format!("/guilds/{server_id}/channels"), &body).await?;
            tracing::info!(channel = wish.name, "made a channel in the Discord server");

            channel
        }
    };

    Ok(ServerChannel {
        id: read_text(&channel, "id")?,
        tags: channel["available_tags"].as_array().cloned().unwrap_or_default(),
    })
}
