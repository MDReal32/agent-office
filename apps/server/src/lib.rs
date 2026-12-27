//! The agent office: a server that runs Claude Code agents in a workspace and serves the page that
//! draws them working in a 3D office, laid out like the NestJS server it replaces, one module per
//! Nest module.

pub mod access;
pub mod activity;
pub mod app;
pub mod auth;
pub mod brief;
pub mod checkout;
pub mod claude;
pub mod cli;
pub mod company;
pub mod constants;
pub mod database;
pub mod events;
pub mod exceptions;
pub mod floor_plan;
pub mod github;
pub mod hiring;
pub mod history;
pub mod hook;
pub mod http_headers;
pub mod launch;
pub mod limits;
pub mod mcp;
pub mod messages;
pub mod multirepo;
pub mod office;
pub mod page;
pub mod programs;
pub mod roster;
pub mod session;
pub mod settings;
pub mod setup;
pub mod validation;
pub mod work;
pub mod workspace;
