//! `agent-office`: starts the office in the workspace it runs in, once setup has finished there, and
//! opens it in the default browser.

pub mod browser_command;
pub mod check_setup_finished;
pub mod constants;
pub mod find_browser_command;
pub mod launch_error;
pub mod listen_address;
pub mod open_in_browser;
pub mod open_office_state;
pub mod read_workspace_settings;
pub mod serve_office;
pub mod start_office;
pub mod wait_for_shutdown;
