use serde::{Deserialize, Serialize};

use super::note_kind::NoteKind;

/// Something the owner is to be told and wasn't yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnerNote {
    pub id: i64,
    pub kind: NoteKind,
    /// What it is about. A newer note about the same thing takes its place.
    pub topic: Option<String>,
    pub text: String,
    /// The feature this reply took on, whose progress is then shown in the same message.
    pub feature_id: Option<i64>,
    pub created_at: i64,
}

impl OwnerNote {
    pub fn reply(text: impl Into<String>) -> Self {
        Self::new(NoteKind::Reply, None, text.into())
    }

    pub fn question(topic: &str, text: impl Into<String>) -> Self {
        Self::new(NoteKind::Question, Some(topic), text.into())
    }

    pub fn release(topic: &str, text: impl Into<String>) -> Self {
        Self::new(NoteKind::Release, Some(topic), text.into())
    }

    pub fn news(topic: &str, text: impl Into<String>) -> Self {
        Self::new(NoteKind::News, Some(topic), text.into())
    }

    fn new(kind: NoteKind, topic: Option<&str>, text: String) -> Self {
        Self {
            id: 0,
            kind,
            topic: topic.map(str::to_owned),
            text,
            feature_id: None,
            created_at: 0,
        }
    }
}
