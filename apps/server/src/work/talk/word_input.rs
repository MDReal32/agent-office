use serde::Deserialize;

use super::check_word::check_word;
use super::speaker::Speaker;
use crate::validation::validate::Validate;

/// Something an agent says or asks, to one colleague or to whoever knows.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WordInput {
    pub text: String,
    #[serde(default)]
    pub to: Option<Speaker>,
}

impl Validate for WordInput {
    fn validate(&self) -> Result<(), String> {
        if self.to == Some(Speaker::Owner) {
            return Err("the owner reads along, but isn't there to answer: turn to a colleague".to_owned());
        }

        check_word("text", &self.text)
    }
}
