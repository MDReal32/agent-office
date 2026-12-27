/// What the copy of a task's work is called that a colleague reads.
pub fn name_reading_folder(task_id: i64) -> String {
    format!("{task_id}-reading")
}
