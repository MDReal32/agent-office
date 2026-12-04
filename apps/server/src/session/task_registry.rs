use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Debug, Default)]
struct RegisteredTasks {
    occupant_by_task: HashMap<String, String>,
    occupant_by_tool_use: HashMap<String, String>,
}

/// Remembers which occupant runs each task, by the task's id and by the id of the Agent tool call
/// that started it, since Claude Code names a subagent's messages by that call and its progress by
/// the task.
#[derive(Debug, Default)]
pub struct TaskRegistry {
    tasks: Mutex<RegisteredTasks>,
}

impl TaskRegistry {
    pub fn register(&self, task_id: &str, tool_use_id: Option<&str>, occupant_id: &str) {
        let mut tasks = self.lock();
        tasks
            .occupant_by_task
            .insert(task_id.to_owned(), occupant_id.to_owned());
        if let Some(tool_use_id) = tool_use_id {
            tasks
                .occupant_by_tool_use
                .insert(tool_use_id.to_owned(), occupant_id.to_owned());
        }
    }

    pub fn occupant_of_task(&self, task_id: &str) -> Option<String> {
        self.lock().occupant_by_task.get(task_id).cloned()
    }

    pub fn occupant_of_tool_use(&self, tool_use_id: &str) -> Option<String> {
        self.lock().occupant_by_tool_use.get(tool_use_id).cloned()
    }

    fn lock(&self) -> MutexGuard<'_, RegisteredTasks> {
        self.tasks.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
