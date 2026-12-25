//! The Claude Code client: runs Claude Code as a process and talks to it over its stream-json
//! protocol, as the Agent SDK does, answering the tool-use requests it sends back.

pub mod agent_session;
pub mod answer_control_request;
pub mod ask_claude;
pub mod backup_model;
pub mod build_claude_args;
pub mod build_initialize_request;
pub mod claude_code_manifest;
pub mod claude_code_platform;
pub mod claude_download_error;
pub mod claude_error;
pub mod claude_host;
pub mod claude_process_session;
pub mod claude_process_starter;
pub mod claude_project_folder_name;
pub mod claude_session_exists;
pub mod claude_session_options;
pub mod claude_starter;
pub mod constants;
pub mod effort_level;
pub mod ensure_claude_code;
pub mod find_claude_config_directory;
pub mod find_claude_executable;
pub mod log_claude_errors;
pub mod messages;
pub mod one_off_host;
pub mod pending_control_requests;
pub mod read_claude_output;
pub mod received_message;
pub mod save_claude_code;
pub mod session_connection;
pub mod start_claude_process;
pub mod tool_use_decision;
pub mod tool_use_request;
pub mod user_message;
pub mod write_claude_input;
