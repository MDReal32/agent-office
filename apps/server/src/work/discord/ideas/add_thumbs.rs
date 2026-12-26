use super::constants::{APPROVE, REJECT};
use super::reaction_path::reaction_path;
use crate::work::discord::discord_api::DiscordApi;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// Puts both thumbs under every version of the idea, so the owner only has to press one.
pub async fn add_thumbs(tools: &WorkTools, api: &DiscordApi, post_id: &str, id: i64) -> Result<(), SendError> {
    let Some(idea) = tools.ideas.store.idea(id)? else {
        return Ok(());
    };
    for (index, word) in idea.words.iter().enumerate() {
        let Some(message_id) = word
            .message_id
            .as_ref()
            .filter(|_| word.is_version && !word.has_buttons)
        else {
            continue;
        };
        for emoji in [APPROVE, REJECT] {
            let path = format!("{}/@me", reaction_path(post_id, message_id, emoji));
            match api.client.put(&path).await {
                Ok(_) | Err(SendError::Gone) => {}
                Err(error) => return Err(error),
            }
        }
        tools
            .ideas
            .store
            .change(id, |idea| idea.words[index].has_buttons = true)?;
    }

    Ok(())
}
