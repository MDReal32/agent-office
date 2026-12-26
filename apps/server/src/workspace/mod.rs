//! The workspace the agents work in, which is the one the office is started inside, and how it
//! describes itself in `.claude/office/office.yml`, read once at start.

pub mod alpha_config;
pub mod app_config;
pub mod assistant_config;
pub mod company_config;
pub mod constants;
pub mod coordinator_config;
pub mod default_agents_path;
pub mod describe_config_error;
pub mod find_workspace_root;
pub mod is_program_name;
pub mod is_workspace_path;
pub mod load_office_config;
pub mod mobile_config;
pub mod office_config;
pub mod owner_chat_config;
pub mod production_config;
pub mod program_server_config;
pub mod project_config;
pub mod quiet_hours;
pub mod read_quoted_field;
pub mod require_workspace_path;
pub mod sign_in_config;
pub mod task_platform_config;
pub mod usage_thresholds;
pub mod validate_company_config;
pub mod validate_office_config;
pub mod validate_work_config;
pub mod work_agents;
pub mod work_config;
pub mod workspace_error;
pub mod writer_config;
