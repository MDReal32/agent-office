//! The workspace the agents work in, which is the one the office is started inside, and how it
//! describes itself in `.claude/office/office.yml`, or in the `office.yml` of an office home, read once at
//! start.

pub mod alpha_config;
pub mod app_config;
pub mod assistant_config;
pub mod company_config;
pub mod constants;
pub mod coordinator_config;
pub mod default_agents_path;
pub mod describe_config_error;
pub mod find_office_layout;
pub mod find_project_directory;
pub mod find_workspace_root;
pub mod home_repository_config;
pub mod is_office_home;
pub mod is_program_name;
pub mod is_workspace_path;
pub mod load_office_config;
pub mod mobile_config;
pub mod multirepo_config;
pub mod office_config;
pub mod office_info;
pub mod office_layout;
pub mod owner_chat_config;
pub mod production_config;
pub mod program_server_config;
pub mod project_config;
pub mod quiet_hours;
pub mod read_home_layout;
pub mod read_quoted_field;
pub mod refuse_shared_directory;
pub mod require_workspace_path;
pub mod sign_in_config;
pub mod task_platform_config;
pub mod usage_thresholds;
pub mod validate_company_config;
pub mod validate_home_config;
pub mod validate_office_config;
pub mod validate_work_config;
pub mod work_agents;
pub mod work_config;
pub mod workspace_error;
pub mod worktree_mode;
pub mod writer_config;
