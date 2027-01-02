use std::path::Path;

use super::constants::BOT_TAKEN;
use super::stay_off_taken_bot::stay_off_taken_bot;
use super::token_files::TokenFiles;
use super::token_holder::TokenHolder;
use super::token_lock::TokenLock;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_note::OwnerNote;

/// Takes the bot's token for this office, for as long as the lock lives. While another running office
/// on this computer holds it, or when that can't be checked, the office stays off Discord for this run.
pub fn take_token(tools: &WorkTools, home: &Path, token: &str) -> Option<TokenLock> {
    let files = TokenFiles::of(home, token);
    let office = TokenHolder {
        name: tools.office_name.clone(),
        folder: tools.office_root.display().to_string(),
    };
    let error = match TokenLock::take(&files, &office) {
        Ok(Some(lock)) => return Some(lock),
        Ok(None) => {
            stay_off_taken_bot(tools, &files.holder);
            return None;
        }
        Err(error) => error,
    };
    tools.chat.leave_discord();
    tracing::error!(%error, "whether another office uses the Discord bot can't be checked, so this one stays off Discord");
    tools.tell_owner(OwnerNote::question(
        BOT_TAKEN,
        format!(
            "I couldn't check whether another office on this computer uses my Discord bot, so I stay off Discord until I'm started again. Everything else here works as usual. What went wrong: {error}."
        ),
    ));

    None
}
