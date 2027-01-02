use serde_json::Value;

use super::server::read_places::read_places;
use crate::settings::discord_settings::DiscordSettings;
use crate::work::flow::work_tools::WorkTools;

/// Notes that the owner is typing to the coordinator, alone with it or in one of their channels, so their next message is waited for.
pub fn take_typing(tools: &WorkTools, settings: &DiscordSettings, event: &Value) -> rusqlite::Result<()> {
    if event["user_id"].as_str() != Some(settings.owner_id.as_str()) {
        return Ok(());
    }
    let is_direct = event["guild_id"].is_null();
    let places = read_places(&tools.store, &settings.server_id)?;
    let channel_id = event["channel_id"].as_str().unwrap_or_default();
    if is_direct || places.place_of(channel_id).is_some() {
        tools.presence.note_sign(tools.clock.now());
    }

    Ok(())
}
