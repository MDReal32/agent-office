use serde_json::Value;

/// One line of what a finished step's agent did, for whoever watches the office.
pub fn summarize_report(report: &Value) -> String {
    let text = |name: &str| report[name].as_str().filter(|text| !text.trim().is_empty());
    if let Some(summary) = text("summary").or_else(|| text("plan_line")) {
        return summary.to_owned();
    }
    if let Some(bug) = report["bugs"][0]["title"].as_str() {
        return format!("Tested it and found a bug: {bug}");
    }
    if text("verdict") == Some("pass") {
        return "Tested it, and it works.".to_owned();
    }

    if report["vision"].is_array() {
        return "Read the project and noted how it works.".to_owned();
    }

    "Finished this step.".to_owned()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::summarize_report;

    #[test]
    fn says_what_each_kind_of_step_came_to() {
        for (report, summary) in [
            (json!({ "summary": "The list is kept." }), "The list is kept."),
            (json!({ "plan_line": "Adds a list." }), "Adds a list."),
            (
                json!({ "verdict": "fail", "bugs": [{ "title": "It is empty" }] }),
                "Tested it and found a bug: It is empty",
            ),
            (json!({ "verdict": "pass", "bugs": [] }), "Tested it, and it works."),
            (json!({ "vision": [] }), "Read the project and noted how it works."),
            (json!({}), "Finished this step."),
        ] {
            assert_eq!(summarize_report(&report), summary);
        }
    }
}
