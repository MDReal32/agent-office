use std::sync::Arc;

use super::founder_desks_service::FounderDesksService;

/// A founder at their desk for as long as this lives, held by one of their open event streams.
#[derive(Debug)]
pub struct FounderAttendance {
    pub founder_desks: Arc<FounderDesksService>,
    pub founder_desk_id: String,
}

impl Drop for FounderAttendance {
    fn drop(&mut self) {
        self.founder_desks.depart(&self.founder_desk_id);
    }
}
