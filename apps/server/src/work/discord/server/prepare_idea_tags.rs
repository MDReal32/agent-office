use serde_json::json;

use super::constants::{APPROVED_TAG, FORUM_TAG_LIMIT, REJECTED_TAG};
use super::name_project_tag::name_project_tag;
use super::server_channel::ServerChannel;
use crate::work::discord::discord_client::DiscordClient;
use crate::work::discord::send_error::SendError;

/// Adds the tags that say what became of an idea and which project it is for, beside the owner's own.
pub async fn prepare_idea_tags(
    client: &DiscordClient,
    ideas: &ServerChannel,
    projects: impl Iterator<Item = &String>,
) -> Result<(), SendError> {
    let verdicts = [(APPROVED_TAG, "✅"), (REJECTED_TAG, "❌")]
        .map(|(name, emoji)| json!({ "name": name, "moderated": true, "emoji_name": emoji }));
    let projects = projects.map(|project| json!({ "name": name_project_tag(project), "moderated": true }));
    let mut tags = ideas.tags.clone();
    for wish in verdicts.into_iter().chain(projects) {
        if tags.iter().any(|tag| tag["name"] == wish["name"]) {
            continue;
        }
        if tags.len() == FORUM_TAG_LIMIT {
            tracing::warn!("the ideas forum has no room for another tag, so some projects' ideas have none");
            break;
        }
        tags.push(wish);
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
