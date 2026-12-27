//! The office's application: what every route shares, and the router that ties the modules together,
//! as Nest's `AppModule` did.

pub mod build_office_router;
pub mod build_office_state;
pub mod office_state;
pub mod office_state_error;
pub mod office_state_sources;
pub mod open_repository_coordinators;
pub mod start_office_tasks;
