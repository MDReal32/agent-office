use serde::{Deserialize, Serialize};

use super::speaker::Speaker;

/// One thing said in a feature's thread.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TalkMessage {
    pub id: i64,
    pub feature_id: i64,
    /// The question it belongs to.
    pub question_id: Option<i64>,
    pub speaker: Speaker,
    pub text: String,
    /// The colleague it is said to.
    pub to: Option<Speaker>,
    /// Whether that colleague still has to have its turn.
    pub is_due: bool,
    /// How often that turn failed.
    pub tries: u32,
    /// Whether the office tells with it how the work went, which its prompts say already.
    pub is_report: bool,
    /// Its name in Discord, once it is there.
    pub discord_id: Option<String>,
    pub created_at: i64,
}

impl TalkMessage {
    pub fn new(feature_id: i64, speaker: Speaker, text: impl Into<String>) -> Self {
        Self {
            id: 0,
            feature_id,
            question_id: None,
            speaker,
            text: text.into(),
            to: None,
            is_due: false,
            tries: 0,
            is_report: false,
            discord_id: None,
            created_at: 0,
        }
    }
}
