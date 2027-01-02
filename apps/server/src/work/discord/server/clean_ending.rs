use super::constants::{HALF_CLEAN_WHILE_HELD, NO_CLEAN_WHILE_HELD};
use crate::work::discord::send_error::SendError;

/// How a clean the owner asked for ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanEnding<'a> {
    Done,
    /// Discord didn't let it go on, and waiting doesn't change that.
    Broken(&'a SendError),
    /// The office is on another server than the one the owner meant.
    OtherServer,
    /// The bot keeps off the server until the owner answers about it.
    Held,
}

impl CleanEnding<'_> {
    /// What the owner hears first about a clean that didn't get to its end, and nothing about one that
    /// did. `has_begun` says whether it changed something before, which they are told after this.
    pub fn describe(self, has_begun: bool) -> Option<String> {
        let cleaning = if has_begun { "finish cleaning" } else { "clean" };

        match self {
            Self::Done => None,
            Self::Broken(error) => Some(format!(
                "I couldn't {cleaning} the Discord server: {error}. Write “clean the server” to try again."
            )),
            Self::OtherServer => Some(format!(
                "I didn't {cleaning} the Discord server, because the office is on another one now. Write “clean the server” to clean this one."
            )),
            Self::Held if has_begun => Some(HALF_CLEAN_WHILE_HELD.to_owned()),
            Self::Held => Some(NO_CLEAN_WHILE_HELD.to_owned()),
        }
    }
}
