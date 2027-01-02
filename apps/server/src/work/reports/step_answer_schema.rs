use serde_json::{Value, json};

use super::brain_report::BrainReport;
use super::build_report::BuildReport;
use super::plan_report::PlanReport;
use super::review_report::ReviewReport;
use super::test_report::TestReport;
use crate::work::tasks::task_phase::TaskPhase;

/// The JSON Schema of a step's closing answer. Only a finished step has a report,
/// and a plan gives its tasks to `roles`.
pub fn step_answer_schema(phase: TaskPhase, roles: &[String]) -> Value {
    let report = match phase {
        TaskPhase::Learn => BrainReport::schema(),
        TaskPhase::Plan => PlanReport::schema(roles),
        TaskPhase::Build | TaskPhase::Fix => BuildReport::schema(),
        TaskPhase::Review => ReviewReport::schema(),
        TaskPhase::TestLocally | TaskPhase::TestAlpha | TaskPhase::TestMobile => TestReport::schema(),
    };

    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["outcome", "note"],
        "properties": {
            "outcome": {
                "type": "string",
                "enum": ["finished", "saved", "waiting", "stuck"],
                "description": "finished: the step is done and report is filled in. saved: you were told to save and stopped. waiting: you asked something in the thread, and nothing is left to do without the answer. stuck: you can't go on, and the note says why."
            },
            "note": {
                "type": "object",
                "additionalProperties": false,
                "required": ["done", "next", "failed_attempts"],
                "properties": {
                    "done": { "type": "string" },
                    "next": { "type": "string" },
                    "failed_attempts": { "type": "string" }
                }
            },
            "report": report
        }
    })
}
