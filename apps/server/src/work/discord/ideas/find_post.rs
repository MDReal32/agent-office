use serde_json::json;

use super::find_tag::find_tag;
use super::name_word::name_word;
use super::read_forum::read_forum;
use crate::work::discord::constants::{SUPPRESS_EMBEDS, SUPPRESS_NOTIFICATIONS};
use crate::work::discord::discord_api::DiscordApi;
use crate::work::discord::list_threads_named::list_threads_named;
use crate::work::discord::read_text::read_text;
use crate::work::discord::send_error::SendError;
use crate::work::discord::server::name_project_tag::name_project_tag;
use crate::work::discord::threads::constants::{THREAD_NAME_LIMIT, THREAD_REST};
use crate::work::flow::work_tools::WorkTools;
use crate::work::ideas::idea::Idea;
use crate::work::ideas::idea_state::IdeaState;

/// The idea's post, a new one for an open idea that has none yet, or None when it needs none.
pub async fn find_post(
    tools: &WorkTools,
    api: &DiscordApi,
    forum_id: &str,
    idea: &Idea,
) -> Result<Option<String>, SendError> {
    if idea.post_id.is_some() {
        return Ok(idea.post_id.clone());
    }
    let title = idea.title.split_whitespace().collect::<Vec<_>>().join(" ");
    let name: String = api.hide_token(&title).chars().take(THREAD_NAME_LIMIT).collect();
    let made = if idea.is_posting {
        find_made_post(tools, api, forum_id, &name).await?
    } else {
        None
    };
    let post_id = match made {
        Some(post_id) => post_id,
        None if idea.state == IdeaState::Open => {
            tools.ideas.store.change(idea.id, |idea| idea.is_posting = true)?;
            make_post(api, forum_id, &name, idea).await?
        }
        None => return Ok(None),
    };
    tools.ideas.store.change(idea.id, |idea| {
        idea.is_posting = false;
        idea.post_id = Some(post_id.clone());
        idea.words[0].message_id = Some(post_id.clone());
    })?;

    Ok(Some(post_id))
}

/// Opens a post without a sound, tagged with the idea's project. Its first message has the same id as
/// the post.
async fn make_post(api: &DiscordApi, forum_id: &str, name: &str, idea: &Idea) -> Result<String, SendError> {
    let forum = read_forum(api, forum_id).await?;
    let tag = find_tag(&forum, &name_project_tag(&idea.project));
    let body = json!({
        "name": name,
        "applied_tags": tag.into_iter().collect::<Vec<_>>(),
        "auto_archive_duration": THREAD_REST,
        "message": {
            "content": api.hide_token(&name_word(&idea.words[0])),
            "allowed_mentions": { "parse": [] },
            "flags": SUPPRESS_EMBEDS | SUPPRESS_NOTIFICATIONS
        }
    });
    let made = api.client.post(&format!("/channels/{forum_id}/threads"), &body).await;

    match made {
        Ok(post) => read_text(&post, "id"),
        Err(SendError::Gone) => Err(SendError::Forbidden("the ideas channel was deleted".to_owned())),
        Err(error) => Err(error),
    }
}

/// The newest post of this name that belongs to no idea, which was made although no answer said so.
async fn find_made_post(
    tools: &WorkTools,
    api: &DiscordApi,
    forum_id: &str,
    name: &str,
) -> Result<Option<String>, SendError> {
    let posts = list_threads_named(&api.client, &api.settings.server_id, forum_id, name).await?;
    let ideas = tools.ideas.store.ideas()?;

    Ok(posts
        .into_iter()
        .find(|post| ideas.iter().all(|idea| idea.post_id.as_ref() != Some(post))))
}
