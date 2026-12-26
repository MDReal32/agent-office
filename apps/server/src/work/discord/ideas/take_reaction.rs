use serde_json::Value;

use super::read_verdict::read_verdict;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::flow::work_tools::WorkTools;

/// Goes by the owner's thumb under a version of an idea. Everybody else's, the bot's own included,
/// count for nothing.
pub fn take_reaction(tools: &WorkTools, settings: &DiscordSettings, event: &Value) -> rusqlite::Result<()> {
    let is_owners = event["user_id"] == settings.owner_id.as_str() && event["guild_id"] == settings.server_id.as_str();
    let (true, Some(verdict)) = (is_owners, read_verdict(&event["emoji"])) else {
        return Ok(());
    };
    let (Some(post_id), Some(message_id)) = (event["channel_id"].as_str(), event["message_id"].as_str()) else {
        return Ok(());
    };
    let Some(idea) = tools.ideas.store.idea_of_post(post_id)? else {
        return Ok(());
    };
    let version = idea.find_word(message_id).filter(|&index| idea.words[index].is_version);
    if version.is_some() {
        tools.ideas.decide(idea.id, verdict, version, None)?;
    }

    Ok(())
}
