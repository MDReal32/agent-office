//! The settings `agent-office setup` saved in the database, read once at start, with any
//! `AGENT_OFFICE_` environment variable overriding its setting.

pub mod apply_setting_overrides;
pub mod check_discord_id;
pub mod check_github_host;
pub mod check_office_url;
pub mod claude_credential;
pub mod constants;
pub mod discord_settings;
pub mod environment;
pub mod is_bare_host;
pub mod office_settings;
pub mod read_discord_settings;
pub mod read_environment;
pub mod read_saved_settings;
pub mod read_time_zone;
pub mod resolve_office_settings;
pub mod save_settings;
pub mod saved_settings;
pub mod setting_key;
pub mod settings_error;
