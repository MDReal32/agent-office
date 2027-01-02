//! What a restart would otherwise lose: the chat and its images, and the ids of the Claude Code
//! sessions the office resumes.

pub mod chat_image;
pub mod chat_image_store_service;
pub mod constants;
pub mod exceptions;
pub mod forget_images;
pub mod media_type_of_image;
pub mod office_history_service;
pub mod save_message_image;
pub mod start_chat_recorder;
pub mod to_chat_record;
pub mod trim_chat;
