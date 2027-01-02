use serde::Deserialize;
use serde_json::{Value, json};

use super::brain_fact::BrainFact;
use crate::work::rules::rules_report::RulesReport;

/// What an agent learned of a project that has no brain yet.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BrainReport {
    pub vision: Vec<BrainFact>,
    pub taste: Vec<BrainFact>,
    pub architecture: Vec<BrainFact>,
    pub decisions: Vec<BrainFact>,
    pub never_do_this: Vec<BrainFact>,
    #[serde(default)]
    pub rules: RulesReport,
}

impl BrainReport {
    pub fn schema() -> Value {
        let facts = |description: &str| {
            json!({
                "type": "array",
                "description": description,
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["text", "is_guess"],
                    "properties": {
                        "text": { "type": "string" },
                        "is_guess": { "type": "boolean", "description": "true unless a file says it in as many words" }
                    }
                }
            })
        };

        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["vision", "taste", "architecture", "decisions", "never_do_this", "rules"],
            "properties": {
                "vision": facts("What the product is for, for whom, and where it is going."),
                "taste": facts("How it looks, sounds and feels, and how its code is written."),
                "architecture": facts("What it is made of, how it is run, tested, built and deployed."),
                "decisions": facts("What was decided before, with the reason when one is given."),
                "never_do_this": facts("What must never be done here, one rule each."),
                "rules": RulesReport::schema()
            }
        })
    }
}
