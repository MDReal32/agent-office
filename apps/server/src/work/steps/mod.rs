//! One agent's step: its session, what it may touch, and how it is saved and stopped.

pub mod build_sandbox_settings;
pub mod close_session;
pub mod constants;
pub mod draw_work_started;
pub mod find_hidden_paths;
pub mod find_programs_in;
pub mod is_host_allowed;
pub mod note_app_use;
pub mod read_step_answer;
pub mod refuse_tool;
pub mod step_access;
pub mod step_desk;
pub mod step_driver_service;
pub mod step_ending;
pub mod step_host;
pub mod step_order;
pub mod step_progress;
pub mod step_result;
pub mod step_run;
pub mod stop_leftover_programs;
pub mod summarize_report;
pub mod write_scope;
