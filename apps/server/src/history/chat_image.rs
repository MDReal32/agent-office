use crate::messages::chat_image_media_type::ChatImageMediaType;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatImage {
    pub media_type: ChatImageMediaType,
    pub bytes: Vec<u8>,
}
