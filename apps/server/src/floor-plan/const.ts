import type { Room } from "@agent-office/api";

export const AGENT_FILE_EXTENSION = ".md";

export const HEX_COLOR = /^#[0-9a-f]{6}$/i;

export const LOBBY_ROOM: Room = { id: "lobby", kind: "lobby" };

export const FOUNDERS_ROOM: Room = { id: "founders", kind: "founders" };
