use super::question::Question;
use super::speaker::Speaker;
use super::talk_message::TalkMessage;
use crate::work::tasks::feature::Feature;

/// Somebody's turn to say something in a feature's thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    pub feature: Feature,
    pub speaker: Speaker,
    pub question: Option<Question>,
    /// The word it answers, or None when the coordinator speaks up because nobody else did.
    pub message: Option<TalkMessage>,
}
