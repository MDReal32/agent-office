use serde_json::{Map, Value};

use super::hook_error::HookError;

/// What Claude Code tells the hook about the event, on its input.
pub fn read_hook_input() -> Result<Map<String, Value>, HookError> {
    Ok(serde_json::from_reader(std::io::stdin().lock())?)
}
