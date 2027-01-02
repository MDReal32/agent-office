use super::constants::{SENT_PICTURES, SENT_SIZE};
use crate::history::chat_image::ChatImage;
use crate::history::chat_image_store_service::ChatImageStoreService;

/// The pictures of the office's chat to send to Discord, as many as fit in one message. One the office
/// no longer keeps is left out.
pub fn read_pictures(images: &ChatImageStoreService, image_ids: &[String]) -> Vec<ChatImage> {
    let mut size = 0;

    image_ids
        .iter()
        .filter_map(|id| images.read(id).ok())
        .take_while(|image| {
            size += image.bytes.len();
            size <= SENT_SIZE
        })
        .take(SENT_PICTURES)
        .collect()
}
