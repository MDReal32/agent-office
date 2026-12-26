use serde::Deserialize;

use super::constants::TITLE_LIMIT;
use crate::validation::validate::Validate;
use crate::work::talk::check_word::check_word;

/// An idea as an agent hands it in.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdeaInput {
    #[serde(default)]
    pub project: Option<String>,
    pub title: String,
    pub text: String,
    /// Whether it is another idea than those it looks like.
    #[serde(default)]
    pub is_different: bool,
}

impl Validate for IdeaInput {
    fn validate(&self) -> Result<(), String> {
        if self.title.trim().is_empty() || self.title.chars().count() > TITLE_LIMIT {
            return Err(format!("title must be 1 to {TITLE_LIMIT} characters"));
        }

        check_word("text", &self.text)
    }
}
