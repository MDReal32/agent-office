use serde::Deserialize;

use crate::validation::validate::Validate;

/// What an agent wants to read of the thread.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThreadReading {
    #[serde(default)]
    pub older: bool,
}

impl Validate for ThreadReading {
    fn validate(&self) -> Result<(), String> {
        Ok(())
    }
}
