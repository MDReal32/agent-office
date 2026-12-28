//! The company brief: what the office found out about the company it works for, in a file of each
//! repository that people can edit and every agent reads. Claude studies the workspace and the web for
//! it, and asks once for what it can't find.

pub mod asked_study;
pub mod brief_answer;
pub mod brief_answers;
pub mod brief_controller;
pub mod brief_draft;
pub mod brief_draft_schema;
pub mod brief_edit;
pub mod brief_overview;
pub mod brief_place;
pub mod brief_query;
pub mod brief_question;
pub mod brief_repository;
pub mod brief_study;
pub mod brief_study_service;
pub mod brief_study_step;
pub mod brief_topics;
pub mod brief_topics_schema;
pub mod build_brief_prompt;
pub mod company_brief;
pub mod company_brief_service;
pub mod constants;
pub mod drafted_question;
pub mod exceptions;
pub mod fill_company_config;
pub mod format_company_brief;
pub mod keep_out_of_git;
pub mod list_brief_places;
pub mod next_study;
pub mod parse_company_brief;
pub mod project_history;
pub mod read_company_brief;
pub mod read_project_history;
pub mod research_finding;
pub mod research_findings;
pub mod research_findings_schema;
pub mod study_queue;
pub mod study_request;
pub mod study_scope;
pub mod trim_blank_lines;
pub mod write_with_folder;
