use super::constants::BOT_TAKEN;
use crate::work::flow::work_tools::WorkTools;

/// Takes back what an earlier run had yet to tell the owner about staying off the bot, since every start
/// checks the bot anew. It has to run before the office first posts its notes for the owner, or that
/// earlier note may still go out.
pub fn forget_taken_bot(tools: &WorkTools) -> rusqlite::Result<()> {
    tools.store.forget_note(BOT_TAKEN)
}
