//! The office's Claude Code sessions: PM's, which every message to PM goes to, and each agent's own
//! that a founder writes to directly, drawn on the page as they work.

pub mod agent_conversation_registry;
pub mod agent_conversations_service;
pub mod agent_message;
pub mod agent_message_delivery;
pub mod build_agent_environment;
pub mod build_agent_role;
pub mod build_coordinator_role;
pub mod build_session_options;
pub mod constants;
pub mod describe_session_failure;
pub mod drive_session;
pub mod exceptions;
pub mod find_mentioned_agent;
pub mod find_resumable_session;
pub mod founder_message;
pub mod is_mention_character;
pub mod is_passed_to_agents;
pub mod mappers;
pub mod mentionable_agent_ids;
pub mod office_session_service;
pub mod publish_founder_message;
pub mod publish_session_event;
pub mod remembered_session;
pub mod run_agent_conversation;
pub mod run_pm_session;
pub mod run_session_on_demand;
pub mod session_activity;
pub mod session_error;
pub mod session_lead;
pub mod session_role;
pub mod session_stage;
pub mod session_tools;
pub mod task_registry;
pub mod tool_denial;
pub mod writers;
