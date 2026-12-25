use rusqlite::Connection;

/// Deletes those of the images in `image_ids`, a message's list as the database keeps it, that no kept
/// message shows.
pub fn forget_images(connection: &Connection, image_ids: &str) -> rusqlite::Result<()> {
    connection.execute(
        "DELETE FROM chat_images
         WHERE id IN (SELECT value FROM json_each(CASE WHEN json_valid(?1) THEN ?1 ELSE '[]' END))
           AND id NOT IN (
             SELECT image.value FROM chat_messages,
               json_each(CASE WHEN json_valid(image_ids) THEN image_ids ELSE '[]' END) AS image
             WHERE image.value IS NOT NULL
           )",
        [image_ids],
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use rusqlite::Connection;

    use crate::database::migrate_database::migrate_database;
    use crate::events::chat_message_event::ChatMessageEvent;
    use crate::history::chat_image_store_service::ChatImageStoreService;
    use crate::history::constants::CHAT_HISTORY_LIMIT;
    use crate::history::office_history_service::OfficeHistoryService;
    use crate::messages::chat_image_media_type::ChatImageMediaType;

    #[test]
    fn an_image_goes_with_the_last_message_that_shows_it() {
        let mut connection = Connection::open_in_memory().unwrap();
        migrate_database(&mut connection).unwrap();
        let database = Arc::new(Mutex::new(connection));
        let images = ChatImageStoreService::new(database.clone());
        let history = OfficeHistoryService::new(database);
        let once = images.save(ChatImageMediaType::Png, b"once").unwrap();
        let twice = images.save(ChatImageMediaType::Png, b"twice").unwrap();
        let not_said_yet = images.save(ChatImageMediaType::Png, b"not said yet").unwrap();
        let say = |image_ids: Option<Vec<String>>| {
            history
                .append_chat(&ChatMessageEvent {
                    actor_id: "founder".to_owned(),
                    text: "Here it is".to_owned(),
                    conversation_id: None,
                    image_ids,
                })
                .unwrap();
        };
        say(Some(vec![once.clone(), twice.clone()]));
        for _ in 1..CHAT_HISTORY_LIMIT {
            say(None);
        }
        assert!(images.read(&once).is_ok());

        say(Some(vec![twice.clone()]));

        assert!(images.read(&once).is_err());
        assert!(images.read(&twice).is_ok());
        assert!(images.read(&not_said_yet).is_ok());
    }
}
