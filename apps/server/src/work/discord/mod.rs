//! Talking with the owner over a Discord bot, through its gateway, so the machine needs no public
//! address.

pub mod catch_up;
pub mod connection_end;
pub mod constants;
pub mod discord_api;
pub mod discord_author;
pub mod discord_message;
pub mod discord_messenger;
pub mod discord_settings;
pub mod gateway_connection;
pub mod gateway_opcode;
pub mod gateway_payload;
pub mod gateway_session;
pub mod random_part;
pub mod snowflake_at;
pub mod split_text;
pub mod start_discord;
pub mod take_message;
pub mod wait_a_little;
