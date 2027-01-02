use serde_json::{Value, json};

use crate::messages::constants::MAX_MESSAGE_IMAGES;
use crate::messages::message_image::MessageImage;
use crate::validation::validate::Validate;

/// The images a prompt's entry carries, in the shape the office takes, leaving out any of a type or
/// size it doesn't keep.
pub fn images_of_entry(entry: &Value) -> Vec<Value> {
    entry["message"]["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|block| block["type"] == "image" && block["source"]["type"] == "base64")
        .map(|block| json!({ "mediaType": block["source"]["media_type"], "data": block["source"]["data"] }))
        .filter(|image| {
            serde_json::from_value::<MessageImage>(image.clone()).is_ok_and(|image| image.validate().is_ok())
        })
        .take(MAX_MESSAGE_IMAGES)
        .collect()
}
