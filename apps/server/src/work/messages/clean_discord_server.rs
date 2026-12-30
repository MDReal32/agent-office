use crate::work::discord::server::clean_request::CleanRequest;
use crate::work::discord::server::constants::{ARCHIVE_CATEGORY, CLEAN_REQUEST};
use crate::work::discord::server::read_clean_request::read_clean_request;
use crate::work::flow::work_tools::WorkTools;
use crate::work::store::incoming_message::IncomingMessage;

/// Keeps the owner's wish for a clean of the Discord server, so the bot does it once the server is
/// ready, also after a restart, and answers what happens now. A clean asked for already stays as it
/// is, so the server is cleaned once. While the bot keeps off the server, or Discord isn't connected
/// in this run, nothing is kept.
pub fn clean_discord_server(tools: &WorkTools, message: &IncomingMessage) -> rusqlite::Result<String> {
    if tools.server_hold.held().is_some() {
        return Ok("I keep off this Discord server until you answer about it, so I don't clean it.".to_owned());
    }
    if !tools.chat.is_on_discord() {
        return Ok("Discord isn't connected in this run, so there is nothing to clean.".to_owned());
    }
    if read_clean_request(&tools.store)?.is_none() {
        let request = CleanRequest {
            asked_at: tools.clock.now(),
            place: message.place.clone(),
        };
        tools.store.set_value(CLEAN_REQUEST, &Some(request))?;
    }
    tools.clean_asked.notify_one();

    Ok(format!(
        "Okay, I'm cleaning the Discord server. Empty channels and categories go, and channels with messages move into “{ARCHIVE_CATEGORY}”. I'll tell you what changed."
    ))
}
