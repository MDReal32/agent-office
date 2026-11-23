import type { Occupant, Room } from "@example-org/office-api";

export const DEPARTMENTS_DIRECTORY = "docs/departments";

export const ROLES_DIRECTORY = "roles";

export const LOBBY_ROOM: Room = { id: "lobby", kind: "lobby" };

export const FOUNDERS_ROOM: Room = { id: "founders", kind: "founders" };

/**
 * PM's coordinator has no agent file: it is the office's own session, so it is seated by hand.
 */
export const PM_OCCUPANT: Occupant = { id: "pm-coordinator", kind: "agent", roomId: "pm" };

/**
 * Every admin signed in to the office shares this one desk. It becomes a desk per signed-in admin
 * once the office tells its visitors apart.
 */
export const FOUNDER_OCCUPANT: Occupant = { id: "founder", kind: "person", roomId: FOUNDERS_ROOM.id };
