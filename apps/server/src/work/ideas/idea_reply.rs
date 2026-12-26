use serde::Deserialize;
use serde_json::{Value, json};

/// What the coordinator says to the owner's comment on an idea.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct IdeaReply {
    pub text: String,
    pub is_new_version: bool,
}

impl IdeaReply {
    pub fn schema() -> Value {
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["text", "is_new_version"],
            "properties": {
                "text": {
                    "type": "string",
                    "description": "What you write in the post: the whole idea as it is now, or a short answer when they only asked something."
                },
                "is_new_version": {
                    "type": "boolean",
                    "description": "Whether the text is the whole idea anew, so that the owner can approve it as it stands."
                }
            }
        })
    }
}
