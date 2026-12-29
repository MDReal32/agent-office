use std::io::ErrorKind;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// The office that holds a bot token on this computer, as the owner knows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenHolder {
    pub name: String,
    pub folder: String,
}

impl TokenHolder {
    /// The holder a file names, or `None` while no office wrote it.
    pub fn read(file: &Path) -> std::io::Result<Option<Self>> {
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };

        Ok(Some(serde_json::from_str(&text)?))
    }
}
