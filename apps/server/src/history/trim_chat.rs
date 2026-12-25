use rusqlite::Connection;

use super::constants::{CHAT_HISTORY_LIMIT, SESSION_CHAT_HISTORY_LIMIT};
use super::forget_images::forget_images;
use crate::floor_plan::constants::SESSION_DESK_PREFIX;

/// Deletes the oldest messages over their limit, in the office's own conversations or in those of the
/// sessions outside it, and the images only they showed.
pub fn trim_chat(connection: &Connection, of_sessions: bool) -> rusqlite::Result<()> {
    let limit = if of_sessions {
        SESSION_CHAT_HISTORY_LIMIT
    } else {
        CHAT_HISTORY_LIMIT
    };
    let mut statement = connection.prepare_cached(
        "DELETE FROM chat_messages
         WHERE coalesce(conversation_id GLOB ?1, 0) = ?2
           AND id <= (SELECT id FROM chat_messages WHERE coalesce(conversation_id GLOB ?1, 0) = ?2
                      ORDER BY id DESC LIMIT 1 OFFSET ?3)
         RETURNING image_ids",
    )?;
    let image_lists = statement
        .query_map(
            rusqlite::params![format!("{SESSION_DESK_PREFIX}*"), of_sessions, limit],
            |row| row.get::<_, Option<String>>(0),
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    image_lists
        .iter()
        .flatten()
        .try_for_each(|image_ids| forget_images(connection, image_ids))
}
