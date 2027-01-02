use super::constants::SESSION_DESK_ID_LENGTH;
use crate::floor_plan::constants::SESSION_DESK_PREFIX;

/// A session's desk: the prefix and the start of the session's id, such as `session-464ad7ab`.
pub fn session_desk_id(session_id: &str) -> String {
    let start: String = session_id.chars().take(SESSION_DESK_ID_LENGTH).collect();

    format!("{SESSION_DESK_PREFIX}{start}")
}
