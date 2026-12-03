import { FOUNDER_DESK_PREFIX, type Occupant, type Room } from "@agent-office/api";

export const ROLES_DIRECTORY = "roles";

export const TARGETS_DIRECTORY = "targets";

export const HEX_COLOR = /^#[0-9a-f]{6}$/i;

export const LOBBY_ROOM: Room = { id: "lobby", kind: "lobby" };

export const FOUNDERS_ROOM: Room = { id: "founders", kind: "founders" };

/**
 * The root account's desk. A prompt typed into a Claude Code session outside the office carries no
 * sign-in, so it is said from here.
 */
export const ROOT_FOUNDER_DESK_ID = `${FOUNDER_DESK_PREFIX}root`;

/**
 * The root account's desk stands in the founders' room from the start, empty until root opens the
 * office page. Every other founder's desk is added the first time they enter.
 */
export const ROOT_FOUNDER_OCCUPANT: Occupant = {
  id: ROOT_FOUNDER_DESK_ID,
  kind: "person",
  roomId: FOUNDERS_ROOM.id,
  department: null,
  person: null
};
