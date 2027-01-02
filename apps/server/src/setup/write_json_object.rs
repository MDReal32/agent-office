use std::path::Path;

use serde::Serialize;
use serde_json::ser::PrettyFormatter;
use serde_json::{Map, Serializer, Value};

use super::find_indentation::find_indentation;
use super::setup_error::SetupError;

/// Writes `object` into `file` with the indentation the file already has, creating the file and its
/// folder when they aren't there.
pub fn write_json_object(file: &Path, object: &Map<String, Value>) -> Result<(), SetupError> {
    let failed = |problem: String| SetupError::Write {
        file: file.to_path_buf(),
        problem,
    };
    let indentation = find_indentation(&std::fs::read_to_string(file).unwrap_or_default());
    let mut text = Vec::new();
    object
        .serialize(&mut Serializer::with_formatter(
            &mut text,
            PrettyFormatter::with_indent(indentation.as_bytes()),
        ))
        .map_err(|error| failed(error.to_string()))?;
    text.push(b'\n');
    if let Some(directory) = file.parent() {
        std::fs::create_dir_all(directory).map_err(|error| failed(error.to_string()))?;
    }

    std::fs::write(file, text).map_err(|error| failed(error.to_string()))
}
