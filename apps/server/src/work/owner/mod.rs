//! What the owner is told, and when: one message at a time, never at night, and nothing twice.

pub mod answering_guard;
pub mod choose_notes;
pub mod constants;
pub mod cut_message;
pub mod feature_topic;
pub mod is_answer_coming;
pub mod is_quiet_time;
pub mod note_kind;
pub mod owner_message;
pub mod owner_note;
pub mod owner_presence;
pub mod prepare_message;
pub mod progress_message;
pub mod quote_lines;
pub mod read_sending_moment;
pub mod sending_attempt;
pub mod sending_moment;
pub mod settle_message;
pub mod write_owner_message;
pub mod write_progress;
