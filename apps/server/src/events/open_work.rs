use indexmap::IndexSet;

use super::constants::OFFICE_WORK_PREFIX;

/// What one actor is at: the office's own work by its ids, and whatever else, such as a turn in the
/// chat, which often ends under another id than it began with.
#[derive(Debug, Default)]
pub struct OpenWork {
    office: IndexSet<String>,
    is_at_something_else: bool,
}

impl OpenWork {
    pub fn start(&mut self, task_id: &str) {
        if task_id.starts_with(OFFICE_WORK_PREFIX) {
            self.office.insert(task_id.to_owned());
        } else {
            self.is_at_something_else = true;
        }
    }

    /// A tool belongs to the office's work when there is some, since nothing says whose it is.
    pub fn note_tool(&mut self) {
        self.is_at_something_else |= self.office.is_empty();
    }

    pub fn finish(&mut self, task_id: &str) {
        if !self.office.shift_remove(task_id) {
            self.finish_turn();
        }
    }

    pub fn finish_turn(&mut self) {
        self.is_at_something_else = false;
    }

    pub fn is_empty(&self) -> bool {
        self.office.is_empty() && !self.is_at_something_else
    }
}
