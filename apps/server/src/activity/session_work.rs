use indexmap::IndexSet;
use tokio::time::Instant;

/// What a session outside the office has under way: the desks it and its subagents work at, and when
/// it last reported anything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionWork {
    pub desk_ids: IndexSet<String>,
    pub heard_at: Instant,
}
