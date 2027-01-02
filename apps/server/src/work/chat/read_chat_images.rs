use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::owner_chat::OwnerChat;
use crate::exceptions::http_exception::HttpException;
use crate::messages::message_image::MessageImage;

/// Images of the chat, as the coordinator is shown them.
pub fn read_chat_images(chat: &OwnerChat, image_ids: &[String]) -> Result<Vec<MessageImage>, HttpException> {
    image_ids
        .iter()
        .map(|id| {
            let image = chat.images.read(id)?;

            Ok(MessageImage {
                media_type: image.media_type,
                data: STANDARD.encode(&image.bytes),
            })
        })
        .collect()
}
