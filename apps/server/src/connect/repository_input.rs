use serde::Deserialize;

use crate::validation::is_blank::is_blank;
use crate::validation::validate::Validate;

const LONGEST_NAME: usize = 300;

/// Which repository the owner wants to connect, or to disconnect.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepositoryInput {
    pub repository: String,
}

impl Validate for RepositoryInput {
    fn validate(&self) -> Result<(), String> {
        if is_blank(&self.repository) || self.repository.chars().count() > LONGEST_NAME {
            return Err(format!("repository must be 1 to {LONGEST_NAME} characters"));
        }

        Ok(())
    }
}
