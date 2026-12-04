//! The workspace's rooms and agents as the superadmin edits them from the page: the rooms in
//! `office.yml`, and the agents' files.

pub mod agent_changes;
pub mod agent_file;
pub mod agent_file_frontmatter;
pub mod agent_files_service;
pub mod agent_tools;
pub mod check_roster_person;
pub mod constants;
pub mod departments_node;
pub mod exceptions;
pub mod find_rooms_mapping;
pub mod format_agent_file;
pub mod is_roster_id;
pub mod office_rooms_service;
pub mod parse_tools;
pub mod read_agent_file;
#[allow(clippy::module_inception)]
pub mod roster;
pub mod roster_agent;
pub mod roster_controller;
pub mod roster_room;
pub mod write_agent_file;
