import type { Occupant } from "./types/occupant";
import type { Room } from "./types/room";

export const DEPARTMENTS_DIRECTORY = "docs/departments";

export const ROLES_DIRECTORY = "roles";

export const LOBBY_ROOM: Room = { id: "lobby", kind: "lobby" };

export const FOUNDERS_ROOM: Room = { id: "founders", kind: "founders" };

/**
 * PM's coordinator has no agent file: it is the office's own session, so it is seated by hand.
 */
export const PM_OCCUPANT: Occupant = { id: "pm-coordinator", kind: "agent", roomId: "pm" };

/**
 * Whoever holds the office token. It becomes each signed-in founder once the office signs people in
 * through the identity service.
 */
export const FOUNDER_OCCUPANT: Occupant = { id: "founder", kind: "person", roomId: FOUNDERS_ROOM.id };
