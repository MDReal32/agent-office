use serde_json::Value;

use super::reaction_path::reaction_path;
use super::read_verdict::read_verdict;
use crate::work::discord::discord_api::DiscordApi;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::ideas::idea::Idea;

/// Finds the owner's thumb under an open idea that Discord didn't tell of, the newest version first. Both
/// thumbs under one version decide nothing.
pub async fn check_thumbs(tools: &WorkTools, api: &DiscordApi, post_id: &str, idea: &Idea) -> Result<(), SendError> {
    for (index, word) in idea.words.iter().enumerate().rev() {
        let Some(message_id) = word.message_id.as_ref().filter(|_| word.is_version) else {
            continue;
        };
        let message = match api
            .client
            .get(&format!("/channels/{post_id}/messages/{message_id}"))
            .await
        {
            Ok(message) => message,
            Err(SendError::Gone) => continue,
            Err(error) => return Err(error),
        };
        let mut verdicts = Vec::new();
        for reaction in message["reactions"].as_array().into_iter().flatten() {
            let Some(verdict) = read_verdict(&reaction["emoji"]).filter(|_| is_pressed(reaction)) else {
                continue;
            };
            let emoji = reaction["emoji"]["name"].as_str().unwrap_or_default();
            let path = reaction_path(post_id, message_id, emoji);
            if !verdicts.contains(&verdict) && is_from_owner(api, &path).await? {
                verdicts.push(verdict);
            }
        }
        if let [verdict] = verdicts[..] {
            tools.ideas.decide(idea.id, verdict, Some(index), None)?;
            return Ok(());
        }
    }

    Ok(())
}

/// Whether anybody but the bot itself reacted like this.
fn is_pressed(reaction: &Value) -> bool {
    let own = u64::from(reaction["me"].as_bool().unwrap_or_default());

    reaction["count"].as_u64().unwrap_or_default() > own
}

/// Discord lists who reacted by their ids, so the owner is the first one after the id before theirs.
async fn is_from_owner(api: &DiscordApi, path: &str) -> Result<bool, SendError> {
    let owner_id = &api.settings.owner_id;
    let before = owner_id.parse::<u64>().unwrap_or_default().saturating_sub(1);
    let users = api.client.get(&format!("{path}?after={before}&limit=1")).await?;

    Ok(users[0]["id"] == owner_id.as_str())
}
