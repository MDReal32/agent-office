use std::sync::PoisonError;

use rusqlite::OptionalExtension;
use sha2::{Digest, Sha256};

use super::chat_image::ChatImage;
use super::exceptions::chat_image_not_found::chat_image_not_found;
use super::media_type_of_image::media_type_of_image;
use crate::database::office_database::OfficeDatabase;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::messages::chat_image_media_type::ChatImageMediaType;

/// Keeps the images sent in the chat in the database, so the chat can name them by id and still show
/// them after a restart.
#[derive(Debug, Clone)]
pub struct ChatImageStoreService {
    database: OfficeDatabase,
}

impl ChatImageStoreService {
    pub fn new(database: OfficeDatabase) -> Self {
        Self { database }
    }

    /// Keeps the image once, and answers its id.
    pub fn save(&self, media_type: ChatImageMediaType, bytes: &[u8]) -> Result<String, HttpException> {
        let image_id = format!("{}.{}", hex::encode(Sha256::digest(bytes)), media_type.extension());
        let connection = self.database.lock().unwrap_or_else(PoisonError::into_inner);
        connection
            .execute(
                "INSERT INTO chat_images (id, media_type, bytes) VALUES (?1, ?2, ?3) ON CONFLICT (id) DO NOTHING",
                rusqlite::params![image_id, media_type.as_str(), bytes],
            )
            .map_err(internal_server_error)?;

        Ok(image_id)
    }

    /// Deletes the images no kept message names. Only for the start: an image is saved a moment before
    /// the message that names it.
    pub fn forget_unused(&self) -> rusqlite::Result<()> {
        let connection = self.database.lock().unwrap_or_else(PoisonError::into_inner);
        connection.execute(
            "DELETE FROM chat_images WHERE id NOT IN (
               SELECT image.value FROM chat_messages,
                 json_each(CASE WHEN json_valid(image_ids) THEN image_ids ELSE '[]' END) AS image
               WHERE image.value IS NOT NULL
             )",
            [],
        )?;

        Ok(())
    }

    pub fn read(&self, image_id: &str) -> Result<ChatImage, HttpException> {
        let Some(media_type) = media_type_of_image(image_id) else {
            return Err(chat_image_not_found());
        };
        let connection = self.database.lock().unwrap_or_else(PoisonError::into_inner);
        let bytes: Option<Vec<u8>> = connection
            .query_row("SELECT bytes FROM chat_images WHERE id = ?1", [image_id], |row| {
                row.get(0)
            })
            .optional()
            .map_err(internal_server_error)?;

        bytes
            .map(|bytes| ChatImage { media_type, bytes })
            .ok_or_else(chat_image_not_found)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use rusqlite::Connection;

    use super::ChatImageStoreService;
    use crate::database::migrate_database::migrate_database;
    use crate::events::chat_message_event::ChatMessageEvent;
    use crate::history::office_history_service::OfficeHistoryService;
    use crate::messages::chat_image_media_type::ChatImageMediaType;

    #[test]
    fn forgets_the_images_no_kept_message_names() {
        let mut connection = Connection::open_in_memory().unwrap();
        migrate_database(&mut connection).unwrap();
        connection
            .execute(
                "INSERT INTO chat_messages (actor_id, text, image_ids) VALUES ('founder', 'unreadable', 'not json')",
                [],
            )
            .unwrap();
        let database = Arc::new(Mutex::new(connection));
        let images = ChatImageStoreService::new(database.clone());
        let named = images.save(ChatImageMediaType::Png, b"named").unwrap();
        let unused = images.save(ChatImageMediaType::Png, b"unused").unwrap();
        OfficeHistoryService::new(database)
            .append_chat(&ChatMessageEvent {
                actor_id: "founder".to_owned(),
                text: "Here it is".to_owned(),
                conversation_id: None,
                image_ids: Some(vec![named.clone()]),
            })
            .unwrap();

        images.forget_unused().unwrap();

        assert_eq!(images.read(&named).unwrap().bytes, b"named");
        assert!(images.read(&unused).is_err());
    }
}
