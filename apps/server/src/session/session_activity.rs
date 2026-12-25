use crate::claude::messages::claude_message::ClaudeMessage;
use crate::claude::messages::system_message::SystemMessage;

/// Whether a session still has something to do: a turn of its own, or tasks in its background.
#[derive(Debug, Default)]
pub struct SessionActivity {
    in_turn: bool,
    background_tasks: usize,
}

impl SessionActivity {
    pub fn note_prompt(&mut self) {
        self.in_turn = true;
    }

    pub fn note_message(&mut self, message: &ClaudeMessage) {
        match message {
            ClaudeMessage::Assistant(assistant) if assistant.parent_tool_use_id.is_none() => self.in_turn = true,
            ClaudeMessage::StreamEvent(stream_event) if stream_event.parent_tool_use_id.is_none() => {
                self.in_turn = true;
            }
            ClaudeMessage::Result(_) => self.in_turn = false,
            ClaudeMessage::System(SystemMessage::BackgroundTasksChanged(changed)) => {
                self.background_tasks = changed.tasks.iter().filter(|task| !task.ambient).count();
            }
            _ => {}
        }
    }

    pub fn is_in_turn(&self) -> bool {
        self.in_turn
    }

    pub fn is_idle(&self) -> bool {
        !self.in_turn && self.background_tasks == 0
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::SessionActivity;

    fn note(activity: &mut SessionActivity, message: Value) {
        activity.note_message(&serde_json::from_value(message).unwrap());
    }

    fn turn_result() -> Value {
        json!({ "type": "result", "subtype": "success", "total_cost_usd": 0.1, "is_error": false, "session_id": "s", "result": "Done" })
    }

    #[test]
    fn is_busy_from_a_prompt_to_the_end_of_its_turn() {
        let mut activity = SessionActivity::default();
        assert!(activity.is_idle());

        activity.note_prompt();
        assert!(!activity.is_idle());
        note(&mut activity, turn_result());

        assert!(activity.is_idle());
    }

    #[test]
    fn stays_busy_while_a_task_runs_in_the_background_but_not_for_a_watcher_of_claude_codes_own() {
        let mut activity = SessionActivity::default();
        activity.note_prompt();
        note(
            &mut activity,
            json!({ "type": "system", "subtype": "background_tasks_changed",
                    "tasks": [{ "task_id": "a", "task_type": "local_agent", "description": "d" },
                              { "task_id": "b", "task_type": "monitor", "description": "d", "ambient": true }] }),
        );
        note(&mut activity, turn_result());
        assert!(!activity.is_idle());

        note(
            &mut activity,
            json!({ "type": "system", "subtype": "background_tasks_changed",
                    "tasks": [{ "task_id": "b", "task_type": "monitor", "description": "d", "ambient": true }] }),
        );

        assert!(activity.is_idle());
    }

    #[test]
    fn is_busy_in_a_turn_it_takes_by_itself_but_not_for_what_a_background_agent_writes() {
        let mut activity = SessionActivity::default();
        let mut reply = json!({ "type": "assistant", "parent_tool_use_id": "toolu-1", "message": { "content": [] } });
        note(&mut activity, reply.clone());
        assert!(activity.is_idle());

        reply["parent_tool_use_id"] = Value::Null;
        note(&mut activity, reply);

        assert!(!activity.is_idle());
    }
}
