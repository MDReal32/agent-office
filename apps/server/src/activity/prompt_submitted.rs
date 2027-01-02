use serde::Deserialize;

use super::activity_source::ActivitySource;
use crate::messages::message_image::MessageImage;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PromptSubmitted {
    #[serde(flatten)]
    pub source: ActivitySource,
    pub prompt_id: Option<String>,
    pub prompt: String,
    pub prompt_images: Option<Vec<MessageImage>>,
}
