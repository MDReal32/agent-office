use serde::Deserialize;
use serde_json::{Value, json};

use super::decisions_schema::decisions_schema;
use super::rule_check::RuleCheck;
use super::texts_schema::texts_schema;
use crate::work::brain::brain_rule::BrainRule;
use crate::work::tasks::decision::Decision;

/// What a builder did in its task.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BuildReport {
    pub summary: String,
    pub rule_checks: Vec<RuleCheck>,
    pub decisions: Vec<Decision>,
    pub red_flags: Vec<String>,
    pub not_verified: Vec<String>,
}

impl BuildReport {
    pub fn schema() -> Value {
        json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["summary", "rule_checks", "decisions", "red_flags", "not_verified"],
            "properties": {
                "summary": { "type": "string", "description": "What changed and why, for the pull request." },
                "rule_checks": {
                    "type": "array",
                    "description": "One entry for every rule of the project brain, R1 and on.",
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["rule", "is_kept"],
                        "properties": {
                            "rule": { "type": "string", "description": "The rule's number, such as R1." },
                            "is_kept": { "type": "boolean", "description": "Whether your change keeps the rule, or has nothing to do with it." }
                        }
                    }
                },
                "decisions": decisions_schema(),
                "red_flags": texts_schema("What touches signing in, payments, stored data or permissions."),
                "not_verified": texts_schema("What you couldn't run or check, and why.")
            }
        })
    }

    /// The rules the builder didn't check, or says it breaks.
    pub fn find_open_rules(&self, rules: &[BrainRule]) -> Vec<BrainRule> {
        rules
            .iter()
            .filter(|rule| {
                !self
                    .rule_checks
                    .iter()
                    .any(|check| check.is_kept && check.rule.trim().eq_ignore_ascii_case(&rule.id))
            })
            .cloned()
            .collect()
    }
}
