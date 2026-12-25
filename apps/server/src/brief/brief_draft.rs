use serde::Deserialize;

use super::company_brief::CompanyBrief;
use super::constants::{BRIEF_MAX_LENGTH, BRIEF_MAX_QUESTIONS};
use super::drafted_question::DraftedQuestion;
use crate::validation::require_at_most::require_at_most;
use crate::validation::require_filled::require_filled;
use crate::validation::validate::Validate;

/// The brief as Claude wrote it after its study.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BriefDraft {
    pub text: String,
    pub questions: Vec<DraftedQuestion>,
    pub changes: String,
}

impl Validate for BriefDraft {
    fn validate(&self) -> Result<(), String> {
        require_filled("text", self.text.trim())?;
        require_at_most("text", &self.text, BRIEF_MAX_LENGTH)?;
        if self.questions.len() > BRIEF_MAX_QUESTIONS {
            return Err(format!("questions: must be at most {BRIEF_MAX_QUESTIONS}"));
        }

        self.questions
            .iter()
            .try_for_each(|drafted| require_filled("question", drafted.question.trim()))
    }
}

impl From<BriefDraft> for CompanyBrief {
    fn from(draft: BriefDraft) -> Self {
        Self {
            text: draft.text.trim().to_owned(),
            questions: draft.questions.into_iter().map(Into::into).collect(),
            changes: Some(draft.changes.trim().to_owned()).filter(|changes| !changes.is_empty()),
        }
    }
}
