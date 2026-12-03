import type { Room } from "@agent-office/api";

export const ROLES_DIRECTORY = "roles";

export const TARGETS_DIRECTORY = "targets";

export const HEX_COLOR = /^#[0-9a-f]{6}$/i;

export const LOBBY_ROOM: Room = { id: "lobby", kind: "lobby" };

export const FOUNDERS_ROOM: Room = { id: "founders", kind: "founders" };
