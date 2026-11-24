import type { Occupant, Room } from "@example-org/office-api";

export const DEPARTMENTS_DIRECTORY = "docs/departments";

export const ROLES_DIRECTORY = "roles";

export const AGENTS_DIRECTORY = ".claude/agents";

/**
 * PM's coordinator has no agent file, so the person it is played as sits in its role's README.
 */
export const PM_PERSON_FILE = "docs/departments/pm/roles/coordinator/README.md";

/**
 * The person every Claude Code session outside the office is drawn as: the founders' assistant.
 */
export const ASSISTANT_PERSON_FILE = ".claude/office/assistant.md";

export const HEX_COLOR = /^#[0-9a-f]{6}$/i;

export const LOBBY_ROOM: Room = { id: "lobby", kind: "lobby" };

export const FOUNDERS_ROOM: Room = { id: "founders", kind: "founders" };

export const MANAGEMENT_ROOM: Room = { id: "management", kind: "department" };

/**
 * Departments that share a room instead of having one each: PM, PO and BA sit together in management.
 */
export const SHARED_ROOM_OF_DEPARTMENT: Partial<Record<string, string>> = {
  ba: MANAGEMENT_ROOM.id,
  pm: MANAGEMENT_ROOM.id,
  po: MANAGEMENT_ROOM.id
};

/**
 * PM's coordinator has no agent file: it is the office's own session, so it is seated by hand.
 */
export const PM_OCCUPANT: Occupant = {
  id: "pm-coordinator",
  kind: "agent",
  roomId: MANAGEMENT_ROOM.id,
  department: "pm",
  person: null
};

/**
 * Every admin signed in to the office shares this one desk. It becomes a desk per signed-in admin
 * once the office tells its visitors apart.
 */
export const FOUNDER_OCCUPANT: Occupant = {
  id: "founder",
  kind: "person",
  roomId: FOUNDERS_ROOM.id,
  department: null,
  person: null
};
