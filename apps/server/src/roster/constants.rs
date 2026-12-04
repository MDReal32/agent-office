use crate::auth::constants::FOUNDER_DESK_PREFIX;
use crate::floor_plan::constants::{FOUNDERS_ROOM_ID, LOBBY_ROOM_ID, SESSION_DESK_PREFIX};

pub const RESERVED_ROOM_IDS: [&str; 2] = [FOUNDERS_ROOM_ID, LOBBY_ROOM_ID];

pub const RESERVED_AGENT_PREFIXES: [&str; 2] = [FOUNDER_DESK_PREFIX, SESSION_DESK_PREFIX];

/// Claude Code lists an agent's tools as one string, its names joined by this.
pub const TOOLS_SEPARATOR: &str = ", ";

/// HR is built into the office: its agent can be changed, but never removed.
pub const HR_AGENT_ID: &str = "hr";

pub const ROOMS_KEY: &str = "rooms";
