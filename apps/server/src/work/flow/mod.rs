//! From a task to a finished step: what is prepared for its agent, and what the office does with the
//! answer.

pub mod add_merge_task;
pub mod add_new;
pub mod add_platform_tasks;
pub mod build_program_servers;
pub mod build_step_access;
pub mod build_step_environment;
pub mod change_brain;
pub mod choose_step_agent;
pub mod comment_on_pull_request;
pub mod constants;
pub mod find_evidence_folder;
pub mod find_red_flags;
pub mod find_test_phase;
pub mod finish_platform_task;
pub mod hand_to_alpha;
pub mod interrupt_step;
pub mod is_learned;
pub mod keep_test_files;
pub mod list_screenshots;
pub mod open_internal_pull_request;
pub mod open_step_clone;
pub mod prepare_step;
pub mod run_step;
pub mod settle_build;
pub mod settle_error;
pub mod settle_learning;
pub mod settle_plan;
pub mod settle_review;
pub mod settle_test;
pub mod step_agent;
pub mod step_error;
pub mod step_scope;
pub mod take_step;
pub mod work_tools;
