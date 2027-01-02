use serde::{Deserialize, Serialize};

use crate::validation::require_at_most::require_at_most;
use crate::validation::validate::Validate;

const LOOK_MAX_LENGTH: usize = 20;

/// How the page's form would draw an agent's person, which may not be a look the page can draw yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UnfinishedLook {
    pub skin: String,
    pub hair: String,
    pub hair_color: String,
    pub top: String,
    pub bottom: String,
    pub glasses: bool,
    pub beard: bool,
}

impl Validate for UnfinishedLook {
    fn validate(&self) -> Result<(), String> {
        [
            ("skin", &self.skin),
            ("hair", &self.hair),
            ("hairColor", &self.hair_color),
            ("top", &self.top),
            ("bottom", &self.bottom),
        ]
        .into_iter()
        .try_for_each(|(field, value)| require_at_most(field, value, LOOK_MAX_LENGTH))
    }
}
