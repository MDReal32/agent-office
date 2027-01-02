//! The office's own routes: the floor plan, the event stream, and the founders' desks while they have
//! the page open.

pub mod build_event_stream;
pub mod chat_service;
pub mod constants;
pub mod exceptions;
pub mod find_addressee;
pub mod find_coordinated_repository;
pub mod founder_attendance;
pub mod founder_desks_service;
pub mod founder_desks_state;
pub mod office_controller;
pub mod send_message;
pub mod send_message_response;
pub mod wait_until_closing;
