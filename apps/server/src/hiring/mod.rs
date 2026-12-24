//! Hiring a new agent the founders saved: HR writes the words, the office opens the pull request that
//! adds the agent, and the agent waits on the floor plan until it is merged and pulled.

pub mod build_hire_prompt;
pub mod check_hires;
pub mod constants;
pub mod exceptions;
pub mod hire;
pub mod hire_change;
pub mod hire_describer_service;
pub mod hire_description;
pub mod hire_description_schema;
pub mod hire_pull_request_service;
pub mod hire_store_service;
pub mod hires_under_way;
pub mod hiring_service;
pub mod is_branch_name;
pub mod plan_hire_room;
pub mod read_pull_request_number;
