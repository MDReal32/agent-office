//! `agent-office hook`: reports a Claude Code session's events to the office that runs in its
//! workspace. The office's plugin runs it for every event, so it starts fast and holds little.

pub mod check_hook_url;
pub mod constants;
pub mod conversation_entry;
pub mod cut_text;
pub mod find_prompt_entry;
pub mod find_said_text;
pub mod hook_error;
pub mod images_of_entry;
pub mod is_person_prompt;
pub mod pick_activity;
pub mod pick_fields;
pub mod pick_prompt_images;
pub mod pick_said_text;
pub mod post_activity;
pub mod read_file_tail;
pub mod read_hook_input;
pub mod report_activity;
pub mod said_in_transcript;
pub mod text_blocks_of_entry;
pub mod transcript_entries;
