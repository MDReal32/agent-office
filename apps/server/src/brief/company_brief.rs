use serde::Serialize;

use super::brief_question::BriefQuestion;

/// The brief's text in Markdown, the questions still open, and what the last study changed in it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CompanyBrief {
    pub text: String,
    pub questions: Vec<BriefQuestion>,
    pub changes: Option<String>,
}
