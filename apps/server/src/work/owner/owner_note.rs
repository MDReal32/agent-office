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
    /// Whether the office's chat shows it already, so only Discord still has to.
    #[serde(default)]
    pub in_chat: bool,
    /// What it answers, when the owner wrote that in the office and Discord doesn't show it.
    #[serde(default)]
    pub quote: Option<String>,
    /// The pictures of the office's chat that belong to the quote.
    #[serde(default)]
    pub image_ids: Vec<String>,
    /// The features this reply took on, whose progress is then shown in the same message.
    #[serde(default)]
    pub feature_ids: Vec<i64>,
    pub created_at: i64,
}

impl OwnerNote {
    pub fn reply(text: impl Into<String>) -> Self {
        Self::new(NoteKind::Reply, None, text.into())
    }

    pub fn production_down(topic: &str, text: impl Into<String>) -> Self {
        Self::new(NoteKind::ProductionDown, Some(topic), text.into())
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
            in_chat: false,
            quote: None,
            image_ids: Vec::new(),
            feature_ids: Vec::new(),
            created_at: 0,
        }
    }
}
