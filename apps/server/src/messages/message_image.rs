use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;

use super::chat_image_media_type::ChatImageMediaType;
use super::constants::MAX_IMAGE_DATA_LENGTH;
use crate::validation::validate::Validate;

/// An image the founder sends, with its bytes as base64.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageImage {
    pub media_type: ChatImageMediaType,
    pub data: String,
}

impl MessageImage {
    /// The image's bytes, or None when its data is no base64.
    pub fn decode(&self) -> Option<Vec<u8>> {
        STANDARD.decode(&self.data).ok()
    }
}

impl Validate for MessageImage {
    fn validate(&self) -> Result<(), String> {
        if self.data.is_empty() || self.data.len() > MAX_IMAGE_DATA_LENGTH {
            return Err(format!(
                "an image's data must be 1 to {MAX_IMAGE_DATA_LENGTH} characters"
            ));
        }
        if self.decode().is_none() {
            return Err("an image's data must be base64".to_owned());
        }

        Ok(())
    }
}
