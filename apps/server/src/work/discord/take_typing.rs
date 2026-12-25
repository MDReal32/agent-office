use serde_json::Value;

use crate::settings::discord_settings::DiscordSettings;
use crate::work::flow::work_tools::WorkTools;

/// Notes that the owner is typing to the bot, so their next message is waited for.
pub fn take_typing(tools: &WorkTools, settings: &DiscordSettings, event: &Value) {
    let is_direct = event["guild_id"].is_null();
    if is_direct && event["user_id"].as_str() == Some(settings.owner_id.as_str()) {
        tools.presence.note_sign(tools.clock.now());
    }
}
