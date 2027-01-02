use std::path::Path;

use super::constants::BOT_TAKEN;
use super::token_holder::TokenHolder;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_note::OwnerNote;

/// Keeps the office off Discord for this run, since another running office on this computer uses its
/// bot, and tells the owner once which office that is and how to have Discord here.
pub fn stay_off_taken_bot(tools: &WorkTools, holder_file: &Path) {
    tools.chat.leave_discord();
    let holder = TokenHolder::read(holder_file).unwrap_or_else(|error| {
        tracing::warn!(%error, "which office uses the Discord bot can't be read");
        None
    });
    let office = match &holder {
        Some(holder) => format!("The office “{}” in {}", holder.name, holder.folder),
        None => "Another office on this computer".to_owned(),
    };
    tracing::warn!(
        office = holder.as_ref().map(|holder| holder.name.as_str()),
        folder = holder.as_ref().map(|holder| holder.folder.as_str()),
        "another running office on this computer uses the Discord bot, so this one stays off Discord until it starts again"
    );

    tools.tell_owner(OwnerNote::question(
        BOT_TAKEN,
        format!(
            "{office} already uses my Discord bot, so I stay off Discord until I'm started again. Everything else here works as usual. To have Discord here, stop that office, or give me another bot with `agent-office setup`, then start me again."
        ),
    ));
}
