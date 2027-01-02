use serde::Deserialize;
use serde_json::{Value, json};

use super::gap::Gap;
use super::speaker::Speaker;
use crate::work::flow::constants::GAP_LIMIT;

/// What a colleague says when it is asked.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Reply {
    pub text: String,
    #[serde(default)]
    pub to: Option<Speaker>,
    #[serde(default)]
    pub is_answer: bool,
    /// What the feature still lacks. Only the coordinator, who knows what was asked for, names any.
    #[serde(default)]
    pub gaps: Vec<Gap>,
}

impl Reply {
    pub fn schema(speaker: Speaker) -> Value {
        let colleagues: Vec<Speaker> = Speaker::COLLEAGUES
            .into_iter()
            .filter(|colleague| *colleague != speaker)
            .collect();

        let mut schema = json!({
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
        });
        if speaker == Speaker::Coordinator {
            schema["properties"]["gaps"] = json!({
                "type": "array",
                "maxItems": GAP_LIMIT,
                "items": Gap::schema(),
                "description": "What this feature must still get to do what the owner asked for, once you made sure of it. A builder, or the tester for its own tests, gets each before the feature is released. Leave out what is among its tasks already, what nobody asked for and what is only a matter of taste."
            });
        }

        schema
    }
}
