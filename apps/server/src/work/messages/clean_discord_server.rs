use crate::work::discord::server::answer_clean_request::answer_clean_request;
use crate::work::discord::server::clean_ending::CleanEnding;
use crate::work::discord::server::clean_report::CleanReport;
use crate::work::discord::server::clean_request::CleanRequest;
use crate::work::discord::server::constants::{ARCHIVE_CATEGORY, NO_CLEAN_WHILE_HELD};
use crate::work::discord::server::keep_clean_request::keep_clean_request;
use crate::work::discord::server::read_clean_request::read_clean_request;
use crate::work::flow::work_tools::WorkTools;
use crate::work::store::incoming_message::IncomingMessage;

/// Keeps the owner's wish for a clean of the Discord server the office is on, so the bot does it once
/// the server is ready, also after a restart, and answers what happens now. While the bot keeps off the
/// server, or Discord isn't connected in this run, nothing is kept. The bot can't start to keep off the
/// server while the wish is being kept, so it always finds a wish that came just before. A wish left
/// over for another server gives way to this one, and the owner first hears how it ended, where they
/// asked for it. The bot doesn't look for a wish meanwhile either, so it never answers that one too.
pub fn clean_discord_server(tools: &WorkTools, message: &IncomingMessage) -> rusqlite::Result<String> {
    let keep_wish = || {
        let Some(server_id) = tools.chat.discord_server() else {
            return Ok(false);
        };
        if let Some(left_over) = read_clean_request(&tools.store)?.filter(|kept| kept.server_id != server_id) {
            answer_clean_request(tools, left_over, CleanEnding::OtherServer);
        }
        let request = CleanRequest {
            asked_at: tools.clock.now(),
            place: message.place.clone(),
            server_id,
            changed: CleanReport::default(),
        };

        keep_clean_request(&tools.store, request).map(|()| true)
    };
    let Some(is_kept) = tools.server_hold.unless_held(keep_wish) else {
        return Ok(NO_CLEAN_WHILE_HELD.to_owned());
    };
    if !is_kept? {
        return Ok("Discord isn't connected in this run, so there is nothing to clean.".to_owned());
    }
    tools.clean_asked.notify_one();

    Ok(format!(
        "Okay, I'm cleaning the Discord server. Empty channels and categories go, and channels with messages move into “{ARCHIVE_CATEGORY}”. I'll tell you what changed."
    ))
}
