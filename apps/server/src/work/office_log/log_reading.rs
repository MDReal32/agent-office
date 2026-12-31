use serde::Deserialize;

use crate::validation::validate::Validate;

/// What an agent wants to read of the office's log.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LogReading {
    /// Words an entry must have, all of them, in any case.
    #[serde(default)]
    pub search: String,
    /// Whether to read also what went well.
    #[serde(default)]
    pub everything: bool,
}

impl Validate for LogReading {
    fn validate(&self) -> Result<(), String> {
        Ok(())
    }
}
