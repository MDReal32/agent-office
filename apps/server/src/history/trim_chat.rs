use rusqlite::Connection;

use super::constants::{CHAT_HISTORY_LIMIT, SESSION_CHAT_HISTORY_LIMIT};
use crate::floor_plan::constants::SESSION_DESK_PREFIX;

/// Deletes the oldest messages over their limit, in the office's own conversations or in those of the
/// sessions outside it.
pub fn trim_chat(connection: &Connection, of_sessions: bool) -> rusqlite::Result<()> {
    let limit = if of_sessions {
        SESSION_CHAT_HISTORY_LIMIT
    } else {
        CHAT_HISTORY_LIMIT
    };
    connection.execute(
        "DELETE FROM chat_messages
         WHERE coalesce(conversation_id GLOB ?1, 0) = ?2
           AND id <= (SELECT id FROM chat_messages WHERE coalesce(conversation_id GLOB ?1, 0) = ?2
                      ORDER BY id DESC LIMIT 1 OFFSET ?3)",
        rusqlite::params![format!("{SESSION_DESK_PREFIX}*"), of_sessions, limit],
    )?;

    Ok(())
}
