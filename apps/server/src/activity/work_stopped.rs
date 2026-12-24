use crate::events::office_event::OfficeEvent;
use crate::events::work_finished_status::WorkFinishedStatus;

/// The work at a desk ends with no report, since its session was interrupted, closed or lost.
pub fn work_stopped(desk_id: String, session_id: &str) -> OfficeEvent {
    OfficeEvent::WorkFinished {
        actor_id: desk_id,
        task_id: session_id.to_owned(),
        status: WorkFinishedStatus::Stopped,
        summary: String::new(),
        usage: None,
        session_id: Some(session_id.to_owned()),
    }
}
