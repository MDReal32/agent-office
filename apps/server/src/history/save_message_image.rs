use axum::http::StatusCode;

use super::chat_image_store_service::ChatImageStoreService;
use crate::exceptions::http_exception::HttpException;
use crate::messages::message_image::MessageImage;

/// Keeps an image a message brought, answering with the id the chat names it by.
pub fn save_message_image(images: &ChatImageStoreService, image: &MessageImage) -> Result<String, HttpException> {
    let bytes = image
        .decode()
        .ok_or_else(|| HttpException::new(StatusCode::BAD_REQUEST, "an image's data must be base64"))?;

    images.save(image.media_type, &bytes)
}
