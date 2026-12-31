use super::activity_memory::ActivityMemory;
use super::session_desk_id::session_desk_id;
use super::work_stopped::work_stopped;
use crate::events::office_event::OfficeEvent;

/// Someone stopped the session's turn, such as with Esc. Its subagents in the background work on.
pub fn map_turn_interrupted(session_id: &str, memory: &mut ActivityMemory) -> Vec<OfficeEvent> {
    let desk_id = session_desk_id(session_id);
    memory.said.remove(&desk_id);
    let is_working = memory
        .work
        .get(session_id)
        .is_some_and(|session| session.desk_ids.contains(&desk_id));
    if !is_working {
        return Vec::new();
    }

    vec![work_stopped(desk_id, session_id)]
}

#[cfg(test)]
mod tests {
    use super::map_turn_interrupted;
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
    fn ends_only_the_work_at_the_session_own_desk() {
        let mut memory = ActivityMemory::default();
        note_session_work("s1", &[work_tool("session-s1"), work_tool("Explore")], &mut memory.work);

        assert_eq!(
            map_turn_interrupted("s1", &mut memory),
            [work_stopped("session-s1".to_owned(), "s1")]
        );
    }

    #[test]
    fn shows_nothing_for_a_session_that_was_not_at_work() {
        assert!(map_turn_interrupted("s1", &mut ActivityMemory::default()).is_empty());
    }
}
