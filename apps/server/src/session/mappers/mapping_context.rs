use crate::floor_plan::seating::Seating;
use crate::session::session_lead::SessionLead;
use crate::session::task_registry::TaskRegistry;

pub struct MappingContext<'a> {
    pub lead: &'a SessionLead,
    pub tasks: &'a TaskRegistry,
    pub seat_agent: &'a (dyn Fn(&str) -> Seating + Sync),
}
