use serde::{Deserialize, Serialize};

use super::idea_state::IdeaState;
use super::idea_word::IdeaWord;
use crate::work::talk::speaker::Speaker;

/// Something the office would build if the owner likes it, with everything said about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Idea {
    pub id: i64,
    pub project: String,
    pub title: String,
    pub state: IdeaState,
    /// What stands in its post, the oldest first. The first one is the idea itself.
    pub words: Vec<IdeaWord>,
    /// Which word the owner approved.
    pub approved_word: Option<usize>,
    /// Why the owner turned it down.
    pub reason: Option<String>,
    /// What it became.
    pub feature_id: Option<i64>,
    /// Whether the office did what the verdict asks of it.
    pub is_settled: bool,
    /// Its post in Discord, once it is there.
    pub post_id: Option<String>,
    /// Whether the post was asked for without an answer yet.
    pub is_posting: bool,
    /// Whether the post shows the verdict and is put away.
    pub is_closed: bool,
    /// How often in a row it couldn't be gone on with, and when that is tried again.
    pub tries: u32,
    pub retry_at: i64,
}

impl Idea {
    pub fn new(project: &str, title: &str, first: IdeaWord) -> Self {
        Self {
            id: 0,
            project: project.to_owned(),
            title: title.to_owned(),
            state: IdeaState::Open,
            words: vec![first],
            approved_word: None,
            reason: None,
            feature_id: None,
            is_settled: false,
            post_id: None,
            is_posting: false,
            is_closed: false,
            tries: 0,
            retry_at: 0,
        }
    }

    /// Whether the office still has to do what the owner decided.
    pub fn needs_settling(&self) -> bool {
        !self.is_settled && matches!(self.state, IdeaState::Approved | IdeaState::Rejected)
    }

    /// Whether the owner said something about it that nobody has answered.
    pub fn has_open_comment(&self) -> bool {
        self.state == IdeaState::Open && self.words.iter().any(IdeaWord::is_open_comment)
    }

    pub fn find_word(&self, message_id: &str) -> Option<usize> {
        self.words
            .iter()
            .position(|word| word.message_id.as_deref() == Some(message_id))
    }

    pub fn newest_version(&self) -> usize {
        self.words.iter().rposition(|word| word.is_version).unwrap_or_default()
    }

    /// What the owner said after this word and before the next version.
    pub fn comments_after(&self, index: usize) -> Vec<&str> {
        self.words
            .iter()
            .skip(index + 1)
            .take_while(|word| !word.is_version)
            .filter(|word| word.speaker == Speaker::Owner)
            .map(|word| word.text.as_str())
            .collect()
    }
}
