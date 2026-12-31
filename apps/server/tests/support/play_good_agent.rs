use serde_json::{Value, json};

use super::scripted_turn::ScriptedTurn;

pub fn finished(report: &Value) -> Option<Value> {
    Some(json!({ "outcome": "finished", "report": report }))
}

/// Plays each agent as it should be: it plans one task, builds it, approves it, and works the app
/// before it passes it.
pub async fn play_good_agent(turn: ScriptedTurn) -> Option<Value> {
    match turn.step() {
        "prepare" => Some(json!({
            "vision": [{ "text": "A shop for books.", "is_guess": true }],
            "taste": [],
            "architecture": [],
            "decisions": [],
            "never_do_this": [],
            "rules": { "scoped": [], "moved": [] },
        })),
        "learn" => finished(&json!({
            "vision": [{ "text": "A shop for books.", "is_guess": true }],
            "taste": [],
            "architecture": [{ "text": "One text file.", "is_guess": false }],
            "decisions": [],
            "never_do_this": [],
        })),
        "plan" => finished(&json!({
            "title": "Wish list",
            "plan_line": "Adds a wish list in one step.",
            "feature_description": "Anyone can keep a wish list.",
            "tasks": [{
                "title": "Keep the list",
                "description": "Keep a list of wishes.",
                "acceptance": ["A wish stays."],
                "depends_on": [],
            }],
            "decisions": [{ "decision": "Keep it in a file", "reason": "It is small", "rejected": "A database" }],
            "red_flags": [],
        })),
        "build" => {
            turn.write(&format!("wishes-{}.txt", turn.session_id), "a wish\n");
            finished(&build_report(&turn.prompt))
        }
        "review" => finished(&json!({
            "verdict": "approve",
            "reasons": [],
            "red_flags": [],
            "summary": "It does what the task says.",
            "checks": "ran",
            "checks_not_run": "Nothing was blocked.",
            "still_unchecked": ["Nobody tried a slow phone."],
        })),
        "test" => {
            assert!(
                turn.may_use("mcp__browser__browser_click", json!({ "ref": "e1" }))
                    .await
            );
            turn.write("e2e/wishes.spec.ts", "test('a wish stays');\n");
            std::fs::write(turn.evidence().join("page-1.png"), "a picture").unwrap();
            finished(&json!({
                "verdict": "pass",
                "tried": ["Added a wish and opened the list again."],
                "bugs": [],
                "not_verified": ["A list of a thousand wishes."],
                "blocked_by": "",
            }))
        }
        "save" => Some(json!({
            "outcome": "saved",
            "note": { "done": "half of it", "next": "the other half", "failed_attempts": "a shortcut" },
            "report": {},
        })),
        _ => None,
    }
}

/// A builder's report that checks every rule its prompt names.
pub fn build_report(prompt: &str) -> Value {
    let checks: Vec<Value> = (1..=20)
        .map(|number| format!("R{number}"))
        .filter(|rule| prompt.contains(rule.as_str()))
        .map(|rule| json!({ "rule": rule, "is_kept": true }))
        .collect();

    json!({
        "summary": "The list is kept.",
        "rule_checks": checks,
        "decisions": [],
        "red_flags": [],
        "not_verified": ["The preview server still runs.", "A slow phone."],
    })
}
