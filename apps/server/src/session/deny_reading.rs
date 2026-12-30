use std::path::PathBuf;

/// The rules of Claude Code's `permissions.deny` that keep a session from reading anything in `places`.
pub fn deny_reading(places: &[PathBuf]) -> Vec<String> {
    places
        .iter()
        .map(|place| format!("Read(/{}/**)", place.display()))
        .collect()
}
