#![allow(dead_code)]

pub mod activity_receiver;
pub mod agents;
pub mod before_git;
#[cfg(unix)]
pub mod changes_since;
pub mod chat_office;
pub mod connect_bot;
pub mod connecting;
pub mod constants;
pub mod copy_test_workspace;
pub mod describe_blog_app;
pub mod fake_claude;
pub mod fake_discord;
pub mod fake_github;
pub mod fake_github_call;
pub mod fake_programs;
pub mod fake_pull_requests;
pub mod fake_server;
pub mod find_place;
#[cfg(unix)]
pub mod folder_snapshot;
pub mod home_beside_a_blog;
pub mod mark_prepared;
pub mod occupant;
pub mod office_response;
pub mod play_good_agent;
pub mod roster_office;
pub mod scripted_claude;
pub mod scripted_prompter;
pub mod scripted_turn;
pub mod serve_as_github;
pub mod serve_github_check;
#[cfg(unix)]
pub mod shop_repository;
pub mod sign_owner_in;
pub mod test_office;
pub mod until;
pub mod work_office;
