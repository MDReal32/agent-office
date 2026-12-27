//! `agent-office`: starts the office in the workspace it runs in, once setup has finished there, and
//! opens it in the default browser.

pub mod bring_claude_code;
pub mod build_background_command;
pub mod check_setup_finished;
pub mod clear_announcement;
pub mod constants;
pub mod create_run_directory;
pub mod end_office;
pub mod find_browser_command;
pub mod find_hook_target;
pub mod find_local_url;
pub mod find_own_executable;
pub mod find_stop_command;
pub mod find_work_directory;
pub mod is_office_of_workspace;
pub mod is_office_running;
pub mod launch_error;
pub mod listen_address;
pub mod office_listener;
pub mod office_lock;
pub mod open_in_browser;
pub mod open_office;
pub mod open_office_in_background;
pub mod open_office_state;
pub mod read_log_tail;
pub mod read_office_process_id;
pub mod read_workspace_settings;
pub mod remove_if_there;
pub mod serve_office;
pub mod start_in_background;
pub mod start_office;
pub mod stop_office;
pub mod system_command;
pub mod wait_for_hangup;
pub mod wait_for_shutdown;
pub mod write_private_file;
