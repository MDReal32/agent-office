use serde::{Deserialize, Serialize};

/// Why the owner is told something, which decides when. In the order a message tells them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NoteKind {
    /// A running product is down, which can't wait for anything.
    ProductionDown,
    /// The answer to what they wrote.
    Reply,
    /// Something only they can settle.
    Question,
    /// A release waits for them.
    Release,
    /// Anything else worth knowing, which waits for the next bundle.
    News,
}
