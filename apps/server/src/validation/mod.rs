//! Request bodies read and checked before a route sees them, as Nest's zod pipe did.

pub mod is_blank;
pub mod is_hidden_letter;
pub mod read_checked;
pub mod require_at_most;
pub mod require_filled;
pub mod valid_json;
pub mod validate;
