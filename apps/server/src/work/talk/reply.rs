use serde::Deserialize;
use serde_json::{Value, json};

use super::speaker::Speaker;

/// What a colleague says when it is asked.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Reply {
    pub text: String,
    #[serde(default)]
    pub to: Option<Speaker>,
    #[serde(default)]
    pub is_answer: bool,
}

impl Reply {
    pub fn schema(speaker: Speaker) -> Value {
        let colleagues: Vec<Speaker> = Speaker::COLLEAGUES
            .into_iter()
            .filter(|colleague| *colleague != speaker)
            .collect();

        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["text", "is_answer"],
            "properties": {
                "text": {
                    "type": "string",
                    "description": "What you write in the thread, short and plain. Empty when you have nothing to add."
                },
                "to": {
                    "type": "string",
                    "enum": colleagues,
                    "description": "The colleague who should say something next. Leave it out when nobody has to."
                },
                "is_answer": {
                    "type": "boolean",
                    "description": "Whether whoever asked can go on with this. Not knowing, or passing it on to somebody else, is no answer."
                }
            }
        })
    }
}
