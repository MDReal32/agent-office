use serde::Deserialize;
use serde_json::{Value, json};

use super::project_checks::ProjectChecks;
use super::red_flag::RedFlag;
use super::review_reason::ReviewReason;
use super::review_verdict::ReviewVerdict;
use super::texts_schema::texts_schema;

/// What a reviewer made of a task's code.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReviewReport {
    pub verdict: ReviewVerdict,
    pub reasons: Vec<ReviewReason>,
    pub red_flags: Vec<RedFlag>,
    pub summary: String,
    pub checks: ProjectChecks,
    /// Which checks couldn't run, and why.
    #[serde(default)]
    pub checks_not_run: String,
    /// What the builder couldn't check and the reviewer couldn't either.
    #[serde(default)]
    pub still_unchecked: Vec<String>,
}

impl ReviewReport {
    pub fn schema() -> Value {
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["verdict", "reasons", "red_flags", "summary", "checks", "checks_not_run", "still_unchecked"],
            "properties": {
                "verdict": { "type": "string", "enum": ["approve", "reject"] },
                "reasons": {
                    "type": "array",
                    "description": "Why it is rejected, each a thing to put right. Empty when it is approved.",
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["problem", "rule", "file"],
                        "properties": {
                            "problem": { "type": "string", "description": "What is wrong, where, and what it leads to." },
                            "rule": { "type": "string", "description": "One general sentence that would have prevented it, for every later task." },
                            "file": { "type": "string", "description": "The file, or an empty string." }
                        }
                    }
                },
                "red_flags": RedFlag::list_schema(),
                "summary": { "type": "string" },
                "checks": { "type": "string", "enum": ["ran", "none", "blocked"], "description": "Whether you ran the project's type check, linter, build and unit tests, as far as it has them. `ran`: all of them ran, also when in another way than the project's own command, on another port, or with errors in files the change doesn't touch. `none`: the project has none. `blocked`: something kept at least one from running. The browser and end-to-end tests are the tester's and don't count." },
                "checks_not_run": { "type": "string", "description": "Only with `blocked`: which check couldn't run, and the error. Otherwise an empty string." },
                "still_unchecked": texts_schema("Of what the builder couldn't check: only what nobody has checked yet and could matter to the people who use the app, each in one plain sentence. Leave out what you checked, what the tester will see by using the app, and what is only about the builder's own tools or servers.")
            }
        })
    }
}
