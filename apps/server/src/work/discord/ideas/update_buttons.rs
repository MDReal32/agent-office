use serde_json::json;

use super::choose_buttons::choose_buttons;
use crate::work::discord::discord_api::DiscordApi;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::ideas::idea::Idea;
use crate::work::ideas::idea_state::IdeaState;

/// Puts the buttons under every version of an open idea, and takes them away once it is decided.
pub async fn update_buttons(tools: &WorkTools, api: &DiscordApi, post_id: &str, idea: &Idea) -> Result<(), SendError> {
    let is_open = idea.state == IdeaState::Open;
    for (index, word) in idea.words.iter().enumerate() {
        let Some(message_id) = word
            .message_id
            .as_ref()
            .filter(|_| word.is_version && word.has_buttons != is_open)
        else {
            continue;
        };
        let path = format!("/channels/{post_id}/messages/{message_id}");
        let body = json!({ "components": choose_buttons(idea, index) });
        match api.client.patch(&path, &body).await {
            Ok(_) | Err(SendError::Gone) => {}
            Err(error) => return Err(error),
        }
        tools.ideas.store.change(idea.id, |idea| {
            idea.words[index].has_buttons = is_open;
        })?;
    }

    Ok(())
}
