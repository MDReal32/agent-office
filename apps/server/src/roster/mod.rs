//! The workspace's rooms and agents as the superadmin edits them from the page: the rooms in
//! `office.yml`, and the agents' files.

pub mod agent_changes;
pub mod agent_draft;
pub mod agent_draft_answer;
pub mod agent_draft_answer_schema;
pub mod agent_draft_author;
pub mod agent_draft_context;
pub mod agent_draft_message;
pub mod agent_draft_request;
pub mod agent_drafter_service;
pub mod agent_file;
pub mod agent_file_frontmatter;
pub mod agent_files_service;
pub mod agent_proposal;
pub mod agent_proposal_input;
pub mod agent_proposal_schema;
pub mod agent_tools;
pub mod build_agent_draft_prompt;
pub mod check_roster_person;
pub mod constants;
pub mod departments_node;
pub mod describe_draft_message;
pub mod describe_office_agent;
pub mod describe_office_room;
pub mod exceptions;
pub mod find_rooms_mapping;
pub mod format_agent_file;
pub mod is_roster_id;
pub mod office_rooms_service;
pub mod office_tools_server;
pub mod parse_tools;
pub mod read_agent_file;
pub mod read_project_notes;
#[allow(clippy::module_inception)]
pub mod roster;
pub mod roster_agent;
pub mod roster_agent_schema;
pub mod roster_controller;
pub mod roster_room;
pub mod set_room_departments;
pub mod unfinished_agent;
pub mod unfinished_draft;
pub mod unfinished_look;
pub mod unfinished_person;
pub mod write_agent_file;
pub mod write_room_departments;
