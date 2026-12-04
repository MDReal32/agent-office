use crate::claude::messages::task_usage::TaskUsage;
use crate::events::work_usage::WorkUsage;

pub fn to_work_usage(usage: TaskUsage) -> WorkUsage {
    WorkUsage {
        total_tokens: usage.total_tokens,
        tool_uses: usage.tool_uses,
        duration_ms: usage.duration_ms,
    }
}
