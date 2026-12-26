use serde_json::json;

use super::check_thumbs::check_thumbs;
use super::was_put_away_by_hand::was_put_away_by_hand;
use crate::work::discord::discord_api::DiscordApi;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::ideas::idea_state::IdeaState;

/// Sees to it that the owner can decide on every open idea: opens the posts Discord put away, and finds
/// what they decided while the office wasn't there.
pub async fn review_posts(tools: &WorkTools, api: &DiscordApi) -> Result<(), SendError> {
    let mut ideas = tools.ideas.store.ideas()?;
    ideas.retain(|idea| idea.state == IdeaState::Open);
    for idea in ideas {
        let Some(post_id) = &idea.post_id else {
            continue;
        };
        let reviewed = async {
            check_thumbs(tools, api, post_id, &idea).await?;
            reopen_post(api, post_id).await
        };
        match reviewed.await {
            Ok(()) => {}
            Err(SendError::Gone) => tools.ideas.drop_post(idea.id)?,
            Err(SendError::Refused(reason)) => {
                tracing::warn!(reason, idea = idea.id, "an idea's post can't be opened again");
            }
            Err(error) => return Err(error),
        }
    }

    Ok(())
}

async fn reopen_post(api: &DiscordApi, post_id: &str) -> Result<(), SendError> {
    let path = format!("/channels/{post_id}");
    let post = api.client.get(&path).await?;
    let is_archived = post["thread_metadata"]["archived"] == true;
    if !is_archived || was_put_away_by_hand(&post) {
        return Ok(());
    }

    api.client.patch(&path, &json!({ "archived": false })).await.map(|_| ())
}
