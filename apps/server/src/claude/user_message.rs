use serde_json::{Value, json};

use crate::messages::message_image::MessageImage;

/// The prompt as Claude Code takes it: plain text, or the images first and the text after them,
/// which is the order Claude reads images best in.
pub fn user_message(text: &str, images: &[MessageImage]) -> Value {
    let content = if images.is_empty() {
        Value::from(text)
    } else {
        let mut blocks: Vec<Value> = images
            .iter()
            .map(|image| {
                json!({
                    "type": "image",
                    "source": {
                        "type": "base64",
                        "media_type": image.media_type.as_str(),
                        "data": image.data,
                    },
                })
            })
            .collect();
        if !text.is_empty() {
            blocks.push(json!({ "type": "text", "text": text }));
        }
        Value::from(blocks)
    };

    json!({
        "type": "user",
        "message": { "role": "user", "content": content },
        "parent_tool_use_id": null,
        "session_id": "",
    })
}
