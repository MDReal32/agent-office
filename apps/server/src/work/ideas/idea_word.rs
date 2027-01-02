use serde::{Deserialize, Serialize};

use crate::work::talk::speaker::Speaker;

/// One message in an idea's post.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdeaWord {
    pub speaker: Speaker,
    pub text: String,
    /// Whether it describes the whole idea, so the owner can decide on it.
    pub is_version: bool,
    /// Whether a comment of the owner's was gone by.
    pub is_answered: bool,
    /// Its name in Discord, once it is there.
    pub message_id: Option<String>,
    /// Whether the buttons to decide with are under it.
    pub has_buttons: bool,
    pub created_at: i64,
}

impl IdeaWord {
    pub fn new(speaker: Speaker, text: impl Into<String>) -> Self {
        Self {
            speaker,
            text: text.into(),
            is_version: false,
            is_answered: false,
            message_id: None,
            has_buttons: false,
            created_at: 0,
        }
    }

    pub fn version(speaker: Speaker, text: impl Into<String>) -> Self {
        Self {
            is_version: true,
            ..Self::new(speaker, text)
        }
    }

    pub fn is_open_comment(&self) -> bool {
        self.speaker == Speaker::Owner && !self.is_answered
    }
}
