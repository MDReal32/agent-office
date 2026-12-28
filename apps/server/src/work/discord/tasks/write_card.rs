use super::constants::{CARD_LENGTH, PLAN_LENGTH};
use super::name_task::name_task;
use super::write_stage::write_stage;
use crate::work::discord::threads::constants::THREAD_NAME_LIMIT;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::work_task::WorkTask;
use crate::work::text::hide_secrets::hide_secrets;
use crate::work::text::shorten::shorten;

/// What a task's message says now: the answer it was at first, or the task's name, then its plan and
/// how far it is.
pub fn write_card(answer: Option<&str>, feature: &Feature, tasks: &[WorkTask]) -> String {
    let start = answer.map_or_else(
        || format!("**{}**", name_task(feature, THREAD_NAME_LIMIT)),
        str::to_owned,
    );
    let mut lines = Vec::new();
    if !feature.plan_line.is_empty() {
        lines.push(shorten(&feature.plan_line, PLAN_LENGTH));
    }
    lines.push(write_stage(feature, tasks));
    let gap = if answer.is_some() { "\n\n" } else { "\n" };

    hide_secrets(&format!("{start}{gap}{}", lines.join("\n")))
        .chars()
        .take(CARD_LENGTH)
        .collect()
}
