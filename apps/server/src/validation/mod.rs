//! Request bodies read and checked before a route sees them, as Nest's zod pipe did.

pub mod require_filled;
pub mod valid_json;
pub mod validate;
