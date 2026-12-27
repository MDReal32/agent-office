use crate::work::talk::speaker::Speaker;

/// Whose handoffs belong together: those of one role on one task. A reviewer doesn't read what the
/// builder says of its own work, and a tester nothing of how it was built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandoffWriter {
    pub task_id: i64,
    pub role: Speaker,
}
