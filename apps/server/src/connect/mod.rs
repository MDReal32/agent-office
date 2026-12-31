//! Connecting a further repository to an office home while the office runs: the coordinator finds it, the
//! owner says yes on the page, and everyone in the office goes by it at once.

pub mod add_home_repository;
pub mod add_repository;
pub mod cannot_ask;
pub mod clone_repository;
pub mod commit_repository;
pub mod connect_error;
pub mod connect_input;
pub mod connection;
pub mod connection_answer;
pub mod connection_controller;
pub mod connection_state;
pub mod constants;
pub mod describe_clone_failure;
pub mod describe_connected;
pub mod disconnect_error;
pub mod exceptions;
pub mod find_repository;
pub mod found_repositories;
pub mod github_repository;
pub mod home_reader_service;
pub mod home_server;
pub mod home_view;
pub mod list_github_repositories;
pub mod name_repository;
pub mod remove_home_repository;
pub mod repository_connector_service;
