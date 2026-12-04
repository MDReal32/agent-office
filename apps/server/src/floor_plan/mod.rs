//! The office's floor plan: the workspace's rooms, who sits where, and who is present.

pub mod agent_frontmatter;
pub mod build_floor_plan;
pub mod checked_person;
pub mod checked_text;
pub mod constants;
#[allow(clippy::module_inception)]
pub mod floor_plan;
pub mod floor_plan_error;
pub mod floor_plan_layout;
pub mod floor_plan_service;
pub mod floor_plan_state;
pub mod gender;
pub mod hair_style;
pub mod is_hex_color;
pub mod load_floor_plan;
pub mod occupant;
pub mod occupant_ids;
pub mod occupant_kind;
pub mod person;
pub mod person_frontmatter;
pub mod person_look;
pub mod place_agent;
pub mod pull_request_link;
pub mod read_frontmatter;
pub mod read_person;
pub mod read_workspace_agent;
pub mod read_workspace_agents;
pub mod room;
pub mod room_kind;
pub mod room_of_department;
pub mod seating;
pub mod sort_by_seating_order;
pub mod split_frontmatter;
pub mod split_markdown;
pub mod workspace_agent;
