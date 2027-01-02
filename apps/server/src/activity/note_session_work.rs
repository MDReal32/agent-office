use std::collections::HashMap;

use tokio::time::Instant;

use super::session_work::SessionWork;
use crate::events::office_event::OfficeEvent;

/// Notes at which desks a session has work under way after what it reported, and that it was heard.
pub fn note_session_work(session_id: &str, events: &[OfficeEvent], work: &mut HashMap<String, SessionWork>) {
    let mut desk_ids = work
        .remove(session_id)
        .map(|session| session.desk_ids)
        .unwrap_or_default();
    for event in events {
        match event {
            OfficeEvent::WorkStarted { actor_id, .. } | OfficeEvent::WorkTool { actor_id, .. } => {
                desk_ids.insert(actor_id.clone());
            }
            OfficeEvent::WorkFinished { actor_id, .. } => {
                desk_ids.shift_remove(actor_id);
            }
            _ => {}
        }
    }
    if desk_ids.is_empty() {
        return;
    }

    work.insert(
        session_id.to_owned(),
        SessionWork {
            desk_ids,
            heard_at: Instant::now(),
        },
    );
}
