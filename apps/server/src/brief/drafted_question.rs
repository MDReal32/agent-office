use serde::Deserialize;

use super::brief_question::BriefQuestion;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DraftedQuestion {
    pub question: String,
    pub why: String,
    pub guess: String,
}

impl From<DraftedQuestion> for BriefQuestion {
    fn from(drafted: DraftedQuestion) -> Self {
        Self {
            question: drafted.question.trim().to_owned(),
            why: drafted.why.trim().to_owned(),
            guess: drafted.guess.trim().to_owned(),
            answer: None,
        }
    }
}
