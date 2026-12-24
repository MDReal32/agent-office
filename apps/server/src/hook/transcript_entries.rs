use serde_json::Value;

/// The conversation's own entries of a transcript, the latest first, each read only when it is asked
/// for. A subagent's entries are left out, and so is a line that isn't JSON, such as the last one while
/// Claude Code is still writing it.
pub fn transcript_entries(tail: &str) -> impl Iterator<Item = Value> {
    tail.rsplit('\n')
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|entry| entry["isSidechain"] != true)
}
