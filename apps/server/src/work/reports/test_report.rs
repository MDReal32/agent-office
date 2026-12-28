use serde::Deserialize;
use serde_json::{Value, json};

use super::found_bug::FoundBug;
use super::test_verdict::TestVerdict;
use super::texts_schema::texts_schema;

/// What a tester did with the app and found.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TestReport {
    pub verdict: TestVerdict,
    pub tried: Vec<String>,
    pub bugs: Vec<FoundBug>,
    pub not_verified: Vec<String>,
    pub blocked_by: String,
    /// What the tester saw of a feature that gives a person nothing to press, type or choose.
    #[serde(default)]
    pub only_to_look_at: String,
    /// What the office saw, not what the tester says.
    #[serde(default)]
    pub used_the_app: bool,
    #[serde(default)]
    pub opened_the_app: bool,
}

impl TestReport {
    /// Whether the tester tried the feature itself: worked the app, or opened it and says what there was
    /// to see when there is nothing to work.
    pub fn has_tried_the_feature(&self) -> bool {
        self.used_the_app || (self.opened_the_app && !self.only_to_look_at.trim().is_empty())
    }

    pub fn schema() -> Value {
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["verdict", "tried", "bugs", "not_verified", "blocked_by", "only_to_look_at"],
            "properties": {
                "verdict": { "type": "string", "enum": ["pass", "fail", "blocked"], "description": "blocked only when something other than the project's own code keeps you from using the app" },
                "tried": texts_schema("Each thing you did in the app as a user and what came of it, in plain words."),
                "bugs": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["title", "steps", "expected", "actual"],
                        "properties": {
                            "title": { "type": "string" },
                            "steps": { "type": "string" },
                            "expected": { "type": "string" },
                            "actual": { "type": "string" }
                        }
                    }
                },
                "not_verified": texts_schema("What of the feature you couldn't try, and why."),
                "blocked_by": { "type": "string", "description": "What kept you from using the app, or an empty string." },
                "only_to_look_at": { "type": "string", "description": "Empty only when you pressed, typed or chose something in the app. When the feature gives a person nothing of that, such as a text on a page or an address that answers, say here what you opened in the browser and saw there; a pass without it is sent back." }
            }
        })
    }
}
