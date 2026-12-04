//! Turns what a session's Claude Code says into the office events it means.

pub mod map_assistant_message;
pub mod map_content_block;
pub mod map_result_message;
pub mod map_stream_event;
pub mod map_task_notification;
pub mod map_task_progress;
pub mod map_task_started;
pub mod mapping_context;
pub mod to_office_events;
pub mod to_work_finished_status;
pub mod to_work_usage;
