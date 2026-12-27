use serde::Deserialize;
use serde_json::{Value, json};

/// Something the feature still lacks, as the coordinator hands it to a builder.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Gap {
    pub title: String,
    pub description: String,
    pub acceptance: String,
}

impl Gap {
    pub fn schema() -> Value {
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["title", "description", "acceptance"],
            "properties": {
                "title": { "type": "string", "description": "What to put right, in a few words." },
                "description": { "type": "string", "description": "What is missing, where, and what to do about it." },
                "acceptance": { "type": "string", "description": "What must be true when it is done, and can be checked." }
            }
        })
    }
}
