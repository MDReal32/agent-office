use serde_json::{Map, Value};

use super::constants::{OFFICE_SCRIPTS, START_SCRIPT};
use super::package_manager::PackageManager;

const LOCAL_START_COMMAND: &str = "npx agent-office start";

/// How to start the office installed in the workspace: with its script, unless the workspace has a
/// script of its own by that name.
pub fn find_start_command(manager: PackageManager, manifest: &Map<String, Value>) -> String {
    let script = manifest
        .get("scripts")
        .and_then(|scripts| scripts.get(START_SCRIPT))
        .and_then(Value::as_str);
    if OFFICE_SCRIPTS
        .iter()
        .any(|(name, command)| *name == START_SCRIPT && Some(*command) == script)
    {
        return manager.run_script_command(START_SCRIPT);
    }

    LOCAL_START_COMMAND.to_owned()
}
