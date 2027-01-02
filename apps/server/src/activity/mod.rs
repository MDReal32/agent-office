//! The work of every Claude Code session in the workspace, as its hooks report it, drawn at the same
//! desks as the office's own.

pub mod activity_context;
pub mod activity_controller;
pub mod activity_memory;
pub mod activity_service;
pub mod activity_source;
pub mod apply_plan_change;
pub mod check_activity_name;
pub mod check_activity_source;
pub mod check_activity_text;
pub mod check_agent_type;
pub mod check_plan_steps;
pub mod check_tool_input;
pub mod constants;
pub mod end_session_work;
pub mod end_silent_sessions;
pub mod hook_activity;
pub mod is_injected_prompt;
pub mod is_kept_activity_event;
pub mod map_plan_change;
pub mod map_prompt_submitted;
pub mod map_said_text;
pub mod map_session_ended;
pub mod map_subagent_stopped;
pub mod map_tool_used;
pub mod map_turn_ended;
pub mod map_turn_interrupted;
pub mod next_plan;
pub mod note_session_work;
pub mod plan_change;
pub mod prompt_submitted;
pub mod remember_said_texts;
pub mod said_text;
pub mod seat_actor;
pub mod session_desk_id;
pub mod session_work;
pub mod subagent_stopped;
pub mod to_activity_events;
#[cfg(test)]
mod to_activity_events_tests;
pub mod tool_input;
pub mod tool_used;
pub mod turn_stopped;
pub mod work_stopped;
