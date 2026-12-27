use crate::work::service::work_service::WorkService;

/// That the work waits for the plan although nobody holds it, or nothing.
pub fn describe_limit(work: &WorkService) -> &'static str {
    if work.tools.usage.allowance().is_limited() {
        return " Our Claude limit is used up for now, so the office starts as soon as it's free again.";
    }

    ""
}
