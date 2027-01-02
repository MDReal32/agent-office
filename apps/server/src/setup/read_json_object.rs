use std::io::ErrorKind;
use std::path::Path;

use serde_json::{Map, Value};

use super::setup_error::SetupError;

/// The JSON object in `file`, with its keys in the file's order, or an empty one when there is no file.
pub fn read_json_object(file: &Path) -> Result<Map<String, Value>, SetupError> {
    let failed = |problem: String| SetupError::Read {
        file: file.to_path_buf(),
        problem,
    };
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Map::new()),
        Err(error) => return Err(failed(error.to_string())),
    };

    serde_json::from_str(&text).map_err(|error| failed(format!("it is no JSON object: {error}")))
}
