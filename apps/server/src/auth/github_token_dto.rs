use serde::Deserialize;

use crate::validation::validate::Validate;

/// The code GitHub sent the browser back with, and the state it came with.
#[derive(Debug, Clone, Deserialize)]
pub struct GithubTokenDto {
    pub code: String,
    pub state: String,
}

impl Validate for GithubTokenDto {
    fn validate(&self) -> Result<(), String> {
        if self.code.is_empty() || self.state.is_empty() {
            return Err("code and state must not be empty".to_owned());
        }

        Ok(())
    }
}
