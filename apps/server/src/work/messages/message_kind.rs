use serde::Deserialize;

/// What a model takes a message for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageKind {
    NewTask,
    Status,
    Pause,
    Resume,
    Cancel,
    First,
    Usual,
    Last,
    Rule,
    Question,
    OnlyTheOwner,
    Unclear,
}
