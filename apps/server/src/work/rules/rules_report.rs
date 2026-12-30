use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::moved_section::MovedSection;
use super::scoped_rule::ScopedRule;

/// How the project's rules load with less, from the agent that read them all.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RulesReport {
    pub scoped: Vec<ScopedRule>,
    pub moved: Vec<MovedSection>,
}

impl RulesReport {
    pub fn schema() -> Value {
        let paths =
            |description: &str| json!({ "type": "array", "description": description, "items": { "type": "string" } });
        let globs = "Globs from the repository's root, such as `apps/server/**/*.ts`, without braces: write one for each ending. They name the files somebody edits when the rule matters.";

        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["scoped", "moved"],
            "properties": {
                "scoped": {
                    "type": "array",
                    "description": "One entry for each rules file you were named, and for no other.",
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["file", "paths"],
                        "properties": {
                            "file": { "type": "string", "description": "Its path from the repository's root." },
                            "paths": paths(&format!("Empty when it holds whatever is changed. {globs}"))
                        }
                    }
                },
                "moved": {
                    "type": "array",
                    "description": "The sections of CLAUDE.md that become a rules file each.",
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["heading", "file", "paths"],
                        "properties": {
                            "heading": { "type": "string", "description": "The section's heading line as it is there, such as `## Database`. All below it moves too, down to the next heading of its level." },
                            "file": { "type": "string", "description": "A new file for this section alone, such as `.claude/rules/git.md` or `.claude/rules/code-style/database.md`." },
                            "paths": paths(&format!("Empty when it holds for every task. {globs}"))
                        }
                    }
                }
            }
        })
    }
}
