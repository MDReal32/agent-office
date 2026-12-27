use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::failed_attempt::FailedAttempt;

/// What several handoffs come to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SummaryAnswer {
    pub done: String,
    pub decisions: Vec<String>,
    pub failed_attempts: Vec<FailedAttempt>,
    pub still_open: String,
}

impl SummaryAnswer {
    pub fn schema() -> Value {
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["done", "decisions", "failed_attempts", "still_open"],
            "properties": {
                "done": { "type": "string" },
                "decisions": {
                    "type": "array",
                    "items": { "type": "string" },
                    "description": "Each with its reason."
                },
                "failed_attempts": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["attempt", "why_it_failed"],
                        "properties": {
                            "attempt": { "type": "string" },
                            "why_it_failed": { "type": "string" }
                        }
                    }
                },
                "still_open": { "type": "string" }
            }
        })
    }
}
