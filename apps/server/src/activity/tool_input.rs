use serde::Deserialize;

use crate::events::plan_item::PlanItem;

/// The fields of a tool's input the office reads: a subagent's assignment, a handback's report, and
/// the plan tools' changes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct ToolInput {
    pub prompt: Option<String>,
    pub description: Option<String>,
    pub subagent_type: Option<String>,
    pub message: Option<String>,
    pub items: Option<Vec<PlanItem>>,
    pub advance: Option<bool>,
    pub done: Option<Vec<u32>>,
    pub start: Option<u32>,
    pub todos: Option<Vec<PlanItem>>,
}
