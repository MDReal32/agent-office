//! What each run of an agent leaves for the next one, and the summaries that keep that short.

pub mod build_summary_prompt;
pub mod constants;
pub mod describe_handoff;
pub mod describe_history;
pub mod failed_attempt;
pub mod handoff;
pub mod handoff_ending;
pub mod handoff_summary;
pub mod handoff_writer;
pub mod names_a_failure;
pub mod note_handoff;
pub mod read_history;
pub mod shorten_repeated;
pub mod summarize_handoffs;
pub mod summary_answer;
pub mod task_history;
