use serde::{Deserialize, Serialize};

use super::constants::UNFINISHED_NAME_MAX_LENGTH;
use super::unfinished_look::UnfinishedLook;
use crate::validation::require_at_most::require_at_most;
use crate::validation::validate::Validate;

const GENDER_MAX_LENGTH: usize = 20;

/// An agent's person as the page's form holds it, which may still be half filled in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UnfinishedPerson {
    pub name: String,
    pub gender: String,
    pub look: UnfinishedLook,
}

impl Validate for UnfinishedPerson {
    fn validate(&self) -> Result<(), String> {
        require_at_most("name", &self.name, UNFINISHED_NAME_MAX_LENGTH)?;
        require_at_most("gender", &self.gender, GENDER_MAX_LENGTH)?;

        self.look.validate()
    }
}
