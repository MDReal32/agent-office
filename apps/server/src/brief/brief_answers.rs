use serde::Deserialize;

use super::brief_answer::BriefAnswer;
use super::constants::{BRIEF_ANSWER_MAX_LENGTH, BRIEF_MAX_QUESTIONS};
use crate::validation::require_at_most::require_at_most;
use crate::validation::validate::Validate;

/// What a founder tells the office before it studies the company.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BriefAnswers {
    pub answers: Vec<BriefAnswer>,
}

impl Validate for BriefAnswers {
    fn validate(&self) -> Result<(), String> {
        if self.answers.len() > BRIEF_MAX_QUESTIONS {
            return Err(format!("answers: must be at most {BRIEF_MAX_QUESTIONS}"));
        }

        self.answers
            .iter()
            .try_for_each(|answer| require_at_most("answer", &answer.answer, BRIEF_ANSWER_MAX_LENGTH))
    }
}
