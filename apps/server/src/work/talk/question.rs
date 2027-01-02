use serde::{Deserialize, Serialize};

use super::speaker::Speaker;

/// Something an agent asked its colleagues, open until it decides or the owner does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub id: i64,
    pub feature_id: i64,
    pub task_id: i64,
    pub asker: Speaker,
    pub text: String,
    /// Whether somebody answered the asker's last word.
    pub has_answer: bool,
    /// Whether the asker has read that answer.
    pub is_answer_seen: bool,
    /// How many seconds nobody said anything while the office could have.
    pub silent_for: i64,
    /// Whether the coordinator has to say what it knows, because nobody else did.
    pub is_coordinator_due: bool,
    pub has_coordinator_spoken: bool,
    /// How often the coordinator's turn failed.
    pub tries: u32,
    /// Whether the owner was asked, which happens once.
    pub is_owner_asked: bool,
    pub closed_at: Option<i64>,
}

impl Question {
    pub fn new(feature_id: i64, task_id: i64, asker: Speaker, text: impl Into<String>) -> Self {
        Self {
            id: 0,
            feature_id,
            task_id,
            asker,
            text: text.into(),
            has_answer: false,
            is_answer_seen: false,
            silent_for: 0,
            is_coordinator_due: false,
            has_coordinator_spoken: asker == Speaker::Coordinator,
            tries: 0,
            is_owner_asked: false,
            closed_at: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.closed_at.is_none()
    }

    /// Whether there is something new for the asker to go on with.
    pub fn is_ready(&self) -> bool {
        !self.is_open() || (self.has_answer && !self.is_answer_seen)
    }

    /// What somebody's word does to it. A word to the asker, or an answer, hands the turn back.
    pub fn hear(&mut self, speaker: Speaker, to: Option<Speaker>, is_answer: bool) {
        self.silent_for = 0;
        if speaker == self.asker {
            self.has_answer = false;
        } else if is_answer || to == Some(self.asker) {
            self.has_answer = true;
            self.is_answer_seen = false;
        }
        if speaker == Speaker::Coordinator {
            self.is_coordinator_due = false;
            self.has_coordinator_spoken = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Question;
    use crate::work::talk::speaker::Speaker;

    #[test]
    fn hands_the_turn_to_and_fro_between_the_asker_and_the_others() {
        let mut question = Question::new(1, 2, Speaker::Builder, "Keep both?");
        question.silent_for = 90;

        question.hear(Speaker::Reviewer, Some(Speaker::Coordinator), false);
        assert_eq!((question.is_ready(), question.silent_for), (false, 0));

        question.hear(Speaker::Reviewer, Some(Speaker::Builder), false);
        assert!(question.is_ready());

        question.hear(Speaker::Builder, None, false);
        assert!(!question.is_ready());

        question.hear(Speaker::Coordinator, None, true);
        question.hear(Speaker::Reviewer, None, false);
        assert!(question.is_ready());
        assert!(question.has_coordinator_spoken);

        question.is_answer_seen = true;
        assert!(!question.is_ready(), "the same words don't bring it back twice");
    }
}
