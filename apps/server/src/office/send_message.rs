use serde::Deserialize;

use crate::messages::constants::{MAX_MESSAGE_IMAGES, MAX_MESSAGE_LENGTH};
use crate::messages::message_image::MessageImage;
use crate::validation::validate::Validate;

/// A founder's chat message, written to PM when `conversation_id` is None or to that agent's own
/// conversation. Its text is read trimmed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendMessage {
    pub text: String,
    #[serde(default)]
    pub images: Vec<MessageImage>,
    #[serde(default)]
    pub conversation_id: Option<String>,
}

impl SendMessage {
    pub fn trimmed_text(&self) -> &str {
        self.text.trim()
    }
}

impl Validate for SendMessage {
    fn validate(&self) -> Result<(), String> {
        let text = self.trimmed_text();
        if text.encode_utf16().count() > MAX_MESSAGE_LENGTH {
            return Err(format!("text: must be at most {MAX_MESSAGE_LENGTH} characters"));
        }
        if self.images.len() > MAX_MESSAGE_IMAGES {
            return Err(format!("images: a message takes at most {MAX_MESSAGE_IMAGES} images"));
        }
        if self.conversation_id.as_deref().is_some_and(str::is_empty) {
            return Err("conversationId: must not be empty".to_owned());
        }
        if text.is_empty() && self.images.is_empty() {
            return Err("a message needs text or an image".to_owned());
        }

        self.images.iter().try_for_each(Validate::validate)
    }
}
