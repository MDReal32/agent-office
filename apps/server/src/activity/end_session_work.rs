use super::activity_memory::ActivityMemory;
use super::session_desk_id::session_desk_id;
use super::work_stopped::work_stopped;
use crate::events::office_event::OfficeEvent;

/// A session that is gone takes its subagents with it, so the work at each of its desks ends, and the
/// office forgets what it remembered of the session.
pub fn end_session_work(session_id: &str, memory: &mut ActivityMemory) -> Vec<OfficeEvent> {
    memory.said.remove(&session_desk_id(session_id));
    memory.plans.remove(session_id);

    memory
        .work
        .remove(session_id)
        .into_iter()
        .flat_map(|session| session.desk_ids)
        .map(|desk_id| work_stopped(desk_id, session_id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::end_session_work;
    use crate::activity::activity_memory::ActivityMemory;
    use crate::activity::note_session_work::note_session_work;
    use crate::activity::work_stopped::work_stopped;
    use crate::events::office_event::OfficeEvent;

    fn work_tool(actor_id: &str) -> OfficeEvent {
        OfficeEvent::WorkTool {
            actor_id: actor_id.to_owned(),
            tool: "Bash".to_owned(),
            detail: None,
        }
    }

    #[test]
    fn ends_the_work_of_the_session_and_its_subagents_but_of_no_other_session() {
        let mut memory = ActivityMemory::default();
        note_session_work(
            "464ad7ab-6e26",
            &[work_tool("session-464ad7ab"), work_tool("Explore"), work_tool("Plan")],
            &mut memory.work,
        );
        note_session_work(
            "464ad7ab-6e26",
            &[work_stopped("Plan".to_owned(), "")],
            &mut memory.work,
        );
        note_session_work("other", &[work_tool("session-other")], &mut memory.work);

        let events = end_session_work("464ad7ab-6e26", &mut memory);

        assert_eq!(
            events,
            [
                work_stopped("session-464ad7ab".to_owned(), "464ad7ab-6e26"),
                work_stopped("Explore".to_owned(), "464ad7ab-6e26")
            ]
        );
        assert_eq!(memory.work.keys().collect::<Vec<_>>(), ["other"]);
        assert!(end_session_work("464ad7ab-6e26", &mut memory).is_empty());
    }
}
