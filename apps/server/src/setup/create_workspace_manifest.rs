use std::path::Path;

use serde_json::{Map, Value, json};

use super::constants::PACKAGE_MANIFEST_FILE;
use super::setup_error::SetupError;
use super::to_package_name::to_package_name;
use super::write_json_object::write_json_object;

/// Gives a workspace that isn't a Node project a private `package.json` to hold the office. Answers
/// whether it created one.
pub fn create_workspace_manifest(workspace_root: &Path) -> Result<bool, SetupError> {
    let file = workspace_root.join(PACKAGE_MANIFEST_FILE);
    if file.exists() {
        return Ok(false);
    }
    let folder_name = workspace_root.file_name().unwrap_or_default().to_string_lossy();
    let manifest = Map::from_iter([
        ("name".to_owned(), Value::String(to_package_name(&folder_name))),
        ("private".to_owned(), json!(true)),
    ]);
    write_json_object(&file, &manifest)?;

    Ok(true)
}
