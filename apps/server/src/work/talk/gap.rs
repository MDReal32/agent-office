use serde::Deserialize;
use serde_json::{Value, json};

/// Something the feature still lacks, as the coordinator hands it to a builder or the tester.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Gap {
    pub title: String,
    pub description: String,
    pub acceptance: String,
    /// Whether it is in the tester's own tests, which no builder can change.
    #[serde(default)]
    pub is_for_tester: bool,
}

impl Gap {
    pub fn schema() -> Value {
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["title", "description", "acceptance", "is_for_tester"],
            "properties": {
                "title": { "type": "string", "description": "What to put right, in a few words." },
                "description": { "type": "string", "description": "What is missing, where, and what to do about it." },
                "acceptance": { "type": "string", "description": "What must be true when it is done, and can be checked." },
                "is_for_tester": { "type": "boolean", "description": "Whether it is to be done in the end-to-end tests alone. Those are the tester's, and no builder can change them." }
            }
        })
    }
}
