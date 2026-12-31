//! The office's events: everything the page draws, and the bus that sends them to every open page.

pub mod chat_message_event;
pub mod constants;
pub mod kept_event;
pub mod office_event;
pub mod office_event_bus;
pub mod office_event_subscription;
pub mod office_work_tracker;
pub mod open_work;
pub mod plan_item;
pub mod plan_item_status;
pub mod serialize_chat_messages;
pub mod tool_call;
pub mod with_arrival;
pub mod work_finished_status;
pub mod work_usage;
