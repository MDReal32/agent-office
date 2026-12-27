use serde::Deserialize;
use serde_json::{Value, json};

use super::decisions_schema::decisions_schema;
use super::planned_task::PlannedTask;
use super::texts_schema::texts_schema;
use crate::work::tasks::decision::Decision;

const TASK_LIMIT: usize = 20;

/// The coordinator's plan of a feature.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PlanReport {
    pub title: String,
    pub plan_line: String,
    pub feature_description: String,
    pub tasks: Vec<PlannedTask>,
    pub decisions: Vec<Decision>,
    pub red_flags: Vec<String>,
}

impl PlanReport {
    /// The schema of a plan, in which each task names one of the `roles` when there are any.
    pub fn schema(roles: &[String]) -> Value {
        let mut schema = json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["title", "plan_line", "feature_description", "tasks", "decisions", "red_flags"],
            "properties": {
                "title": { "type": "string", "description": "The feature in a few plain words." },
                "plan_line": { "type": "string", "description": "The plan in one sentence for the owner, who reads no code, in the language of their own words." },
                "feature_description": { "type": "string", "description": "What the feature does for the people who use the app, screen by screen, with its limits and its empty and error states. The tester gets this and nothing else, so it says nothing of how it is built." },
                "tasks": {
                    "type": "array",
                    "minItems": 1,
                    "maxItems": TASK_LIMIT,
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["title", "description", "acceptance", "depends_on"],
                        "properties": {
                            "title": { "type": "string" },
                            "description": { "type": "string" },
                            "acceptance": texts_schema("What must be true when the task is done, each checkable."),
                            "depends_on": { "type": "array", "items": { "type": "integer", "minimum": 1 }, "description": "The numbers of the earlier tasks in this list it needs first, the first task being 1." }
                        }
                    }
                },
                "decisions": decisions_schema(),
                "red_flags": texts_schema("What touches signing in, payments, stored data or permissions.")
            }
        });
        if !roles.is_empty() {
            let choices: Vec<&str> = roles.iter().map(String::as_str).chain([""]).collect();
            schema["properties"]["tasks"]["items"]["properties"]["agent"] = json!({
                "type": "string",
                "enum": choices,
                "description": "Who does the task: the one of the roles above whose job it is, or an empty string when it is none of theirs."
            });
            schema["properties"]["tasks"]["items"]["required"] =
                json!(["title", "description", "acceptance", "depends_on", "agent"]);
        }

        schema
    }

    /// Why the plan can't be worked on, if it can't.
    pub fn find_problem(&self) -> Option<String> {
        if self.tasks.is_empty() || self.tasks.len() > TASK_LIMIT {
            return Some(format!(
                "a plan has 1 to {TASK_LIMIT} tasks, and this one has {}",
                self.tasks.len()
            ));
        }
        if self.title.trim().is_empty() || self.feature_description.trim().is_empty() {
            return Some("the plan has no title or no feature description".to_owned());
        }

        self.tasks.iter().enumerate().find_map(|(index, task)| {
            task.depends_on
                .iter()
                .find(|&&needed| needed == 0 || needed > index)
                .map(|needed| {
                    format!(
                        "task {} depends on task {needed}, which doesn't come before it",
                        index + 1
                    )
                })
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::PlanReport;

    fn plan(depends_on: [Vec<usize>; 2]) -> PlanReport {
        let tasks: Vec<_> = depends_on
            .iter()
            .map(|depends_on| json!({ "title": "t", "description": "d", "acceptance": [], "depends_on": depends_on }))
            .collect();

        serde_json::from_value(json!({
            "title": "Wish list", "plan_line": "A list.", "feature_description": "People keep things.",
            "tasks": tasks, "decisions": [], "red_flags": []
        }))
        .unwrap()
    }

    #[test]
    fn takes_a_plan_whose_tasks_only_need_earlier_ones() {
        assert_eq!(plan([vec![], vec![1]]).find_problem(), None);
        assert_eq!(
            plan([vec![2], vec![]]).find_problem().unwrap(),
            "task 1 depends on task 2, which doesn't come before it"
        );
    }
}
