use serde::de::DeserializeOwned;
use serde_json::Value;

use super::validate::Validate;

/// A JSON value the office was given outside a request, such as Claude's answer, read as `T` and
/// checked, or which field is wrong and why.
pub fn read_checked<T: DeserializeOwned + Validate>(value: Value) -> Result<T, String> {
    let read: T = serde_path_to_error::deserialize(value).map_err(|error| error.to_string())?;
    read.validate()?;

    Ok(read)
}
