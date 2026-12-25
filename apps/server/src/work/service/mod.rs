//! Keeps the office working by itself: starts steps while the usage allows, stops them when it
//! doesn't, and tells the owner what only they can put right.

pub mod choose_steps;
pub mod constants;
pub mod describe_time;
pub mod describe_usage;
pub mod find_standstill;
pub mod running_step;
pub mod work_service;
