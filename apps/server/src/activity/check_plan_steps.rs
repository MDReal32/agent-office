use super::check_activity_text::check_activity_text;
use super::constants::MAX_PLAN_ITEMS;
use crate::events::plan_item::PlanItem;

/// Refuses a task list longer than `MAX_PLAN_ITEMS`, or with a step too long to report.
pub fn check_plan_steps(field: &str, steps: Option<&[PlanItem]>) -> Result<(), String> {
    let steps = steps.unwrap_or_default();
    if steps.len() > MAX_PLAN_ITEMS {
        return Err(format!("{field}: must be at most {MAX_PLAN_ITEMS} steps"));
    }

    steps
        .iter()
        .try_for_each(|step| check_activity_text(field, Some(&step.content)))
}
