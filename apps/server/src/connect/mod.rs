//! Connecting a further repository to an office home while the office runs: the coordinator finds it, the
//! owner says yes on the page, and everyone in the office goes by it at once. And taking one out again the
//! same way, which moves its folder aside and deletes nothing.

pub mod add_home_repository;
pub mod add_repository;
pub mod cannot_ask;
pub mod clone_repository;
pub mod commit_removed_repository;
pub mod commit_repository;
pub mod connect_error;
pub mod connection;
pub mod connection_answer;
pub mod connection_controller;
pub mod connection_state;
pub mod constants;
pub mod describe_clone_failure;
pub mod describe_connected;
pub mod describe_disconnected;
pub mod describe_move_failure;
pub mod disconnect_error;
pub mod disconnection;
pub mod disconnection_answer;
pub mod disconnection_controller;
pub mod disconnection_state;
pub mod exceptions;
pub mod find_kept_folder;
pub mod find_module_folder;
pub mod find_repository;
pub mod found_repositories;
pub mod github_repository;
pub mod home_reader_service;
pub mod home_requests;
pub mod home_server;
pub mod home_view;
pub mod keep_folder;
pub mod list_github_repositories;
pub mod move_git_folder;
pub mod name_repository;
pub mod remove_home_repository;
pub mod remove_repository;
pub mod remove_submodule;
pub mod remove_submodule_section;
pub mod repository_connector_service;
pub mod repository_disconnector_service;
pub mod repository_input;
