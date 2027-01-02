use std::fmt::{Display, Formatter};

use serde::Deserialize;
use serde_json::{Value, json};

use super::red_flag_subject::RedFlagSubject;

/// A warning for the owner. It names its subject, so that an agent can't warn that nothing is touched.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RedFlag {
    pub subject: RedFlagSubject,
    pub what: String,
}

impl RedFlag {
    pub fn list_schema() -> Value {
        json!({
            "type": "array",
            "description": "What this work changes in how people sign in, in payments, in data that is kept, or in who may do what. Empty when it changes none of them, which is the usual case.",
            "items": {
                "type": "object",
                "additionalProperties": false,
                "required": ["subject", "what"],
                "properties": {
                    "subject": { "type": "string", "enum": ["signing-in", "payments", "stored-data", "permissions"] },
                    "what": { "type": "string", "description": "What changes there, in one plain sentence." }
                }
            }
        })
    }
}

impl Display for RedFlag {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.subject.heading(), self.what.trim())
    }
}
