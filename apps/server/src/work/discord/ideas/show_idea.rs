use super::close_post::close_post;
use super::find_post::find_post;
use super::name_word::name_word;
use super::update_buttons::update_buttons;
use crate::work::discord::discord_api::DiscordApi;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::ideas::idea::Idea;
use crate::work::ideas::idea_state::IdeaState;
use crate::work::talk::speaker::Speaker;

/// Brings one idea's post up to date: what was said, the buttons to decide with, and in the end the
/// verdict.
pub async fn show_idea(tools: &WorkTools, api: &DiscordApi, forum_id: &str, idea: &Idea) -> Result<(), SendError> {
    let Some(post_id) = find_post(tools, api, forum_id, idea).await? else {
        return Ok(());
    };
    let Some(idea) = tools.ideas.store.idea(idea.id)? else {
        return Ok(());
    };
    for (index, word) in idea.words.iter().enumerate() {
        if word.message_id.is_some() || word.speaker == Speaker::Owner {
            continue;
        }
        let nonce = format!("idea-{}-{index}", idea.id);
        let message_id = api.send_text(&post_id, &name_word(word), &nonce, true).await?;
        tools.ideas.store.change(idea.id, |idea| {
            idea.words[index].message_id = Some(message_id);
        })?;
    }
    if idea.state == IdeaState::Open {
        return update_buttons(tools, api, &post_id, &idea).await;
    }
    if idea.needs_settling() {
        return Ok(());
    }
    close_post(tools, api, forum_id, &post_id, &idea).await?;
    tools.ideas.store.change(idea.id, |now| {
        now.is_closed = now.words.len() == idea.words.len() && !now.needs_settling();
    })?;

    Ok(())
}
