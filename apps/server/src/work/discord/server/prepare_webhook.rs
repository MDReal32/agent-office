use serde_json::json;

use super::constants::WEBHOOK_NAME;
use super::webhook::Webhook;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::read_text::read_text;
use crate::work::discord::send_error::SendError;

/// The manager's own webhook in the channel, or a new one. Its token is read from Discord each time
/// and kept nowhere.
pub async fn prepare_webhook(client: &DiscordClient, channel_id: &str) -> Result<Webhook, SendError> {
    let me = read_text(&client.get("/users/@me").await?, "id")?;
    let path = format!("/channels/{channel_id}/webhooks");
    let webhooks = client.get(&path).await?;
    let own = webhooks
        .as_array()
        .into_iter()
        .flatten()
        .find(|webhook| webhook["user"]["id"] == me.as_str() && webhook["token"].is_string());
    let webhook = match own {
        Some(webhook) => webhook.clone(),
        None => client.post(&path, &json!({ "name": WEBHOOK_NAME })).await?,
    };

    Ok(Webhook {
        id: read_text(&webhook, "id")?,
        token: read_text(&webhook, "token")?,
    })
}
