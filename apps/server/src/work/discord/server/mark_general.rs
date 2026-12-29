use serde_json::{Value, json};

use super::constants::GENERAL_TOPIC;
use super::read_mark::read_mark;
use super::read_own_mark::read_own_mark;
use super::write_mark::write_mark;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Puts the office's mark at the end of its `general` channel's topic when it isn't there, in one change
/// that keeps what the owner wrote. A channel that isn't among `channels` was just made, with the topic
/// it was made with.
pub async fn mark_general(
    tools: &WorkTools,
    client: &DiscordClient,
    channels: &Value,
    general_id: &str,
) -> Result<(), SendError> {
    let mark = read_own_mark(tools)?;
    let topic = channels
        .as_array()
        .into_iter()
        .flatten()
        .find(|channel| channel["id"] == general_id)
        .map_or(GENERAL_TOPIC, |channel| channel["topic"].as_str().unwrap_or_default());
    if read_mark(topic).as_ref() == Some(&mark) {
        return Ok(());
    }
    let body = json!({ "topic": write_mark(topic, &mark) });
    client.patch(&format!("/channels/{general_id}"), &body).await?;
    tracing::info!(office = mark.name, "marked the Discord server as this office's");

    Ok(())
}
