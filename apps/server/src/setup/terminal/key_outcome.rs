/// What a key did to an open question.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyOutcome {
    Edited,
    Answered,
    Stopped,
}
