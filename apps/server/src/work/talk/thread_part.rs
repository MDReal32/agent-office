/// Which part of a thread an agent is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadPart {
    /// The owner's words, which are settled, and the newest of the others', as far as a prompt has room for them.
    Newest,
    /// What the others said after the message it saw last.
    After(i64),
    /// The last messages in full, for an agent that needs what was left out.
    Older,
}
