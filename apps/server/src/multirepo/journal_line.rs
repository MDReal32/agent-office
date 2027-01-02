use serde::{Deserialize, Serialize};

use super::undo_step::UndoStep;

/// A line of a migration's journal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JournalLine {
    /// The next change, written before it is made.
    Doing(UndoStep),
    /// The latest change that still stood was taken back.
    Undone,
}
