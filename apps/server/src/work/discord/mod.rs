//! Talking with the owner over a Discord bot, through its gateway, so the machine needs no public
//! address.

pub mod catch_up;
pub mod connection_end;
pub mod constants;
pub mod coordinator_bot;
pub mod coordinator_listener;
pub mod discord_api;
pub mod discord_author;
pub mod discord_client;
pub mod discord_link;
pub mod discord_message;
pub mod edit_progress;
pub mod gateway_connection;
pub mod gateway_listener;
pub mod gateway_opcode;
pub mod gateway_payload;
pub mod gateway_session;
pub mod link_state;
pub mod manager_bot;
pub mod manager_listener;
pub mod message_reference;
pub mod note_seen;
pub mod random_part;
pub mod read_text;
pub mod repeat_sending;
pub mod send_due_message;
pub mod send_error;
pub mod send_notes;
pub mod server;
pub mod snowflake_at;
pub mod start_discord;
pub mod stay_connected;
pub mod take_message;
pub mod take_typing;
pub mod threads;
pub mod wait_a_little;
