//! Who may use the office: this machine or the office's own address for every request, an office access token for every API
//! route but sign-in, the office's key for the hooks' activity, and the superadmin for changing or removing rooms and
//! agents.

pub mod authorize_api_request;
pub mod check_activity_access;
pub mod check_office_access;
pub mod check_superadmin;
pub mod constants;
pub mod exceptions;
pub mod founder_desk_id;
pub mod has_foreign_origin;
pub mod hook_key;
pub mod is_json_request;
pub mod is_local_network_hostname;
pub mod is_loopback_hostname;
pub mod is_loopback_request;
pub mod is_office_request;
pub mod read_bearer_token;
pub mod read_hostname;
pub mod read_request_hostname;
pub mod superadmin_desk_id;
