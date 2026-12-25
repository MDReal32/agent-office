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
    /// What the office saw, not what the tester says.
    #[serde(default)]
    pub used_the_app: bool,
}

impl TestReport {
    pub fn schema() -> Value {
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["verdict", "tried", "bugs", "not_verified", "blocked_by"],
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
                "blocked_by": { "type": "string", "description": "What kept you from using the app, or an empty string." }
            }
        })
    }
}
