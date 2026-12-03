import { FOUNDER_DESK_PREFIX, type Occupant, type Room } from "@example-org/office-api";

export const DEPARTMENTS_DIRECTORY = "docs/departments";

export const ROLES_DIRECTORY = "roles";

export const TARGETS_DIRECTORY = "targets";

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

export const ENGINEERING_ROOM: Room = { id: "engineering", kind: "department" };

export const SYSTEMS_ROOM: Room = { id: "systems", kind: "department" };

/**
 * Departments that share a room instead of having one each: PM, PO, BA and HR, who shape the work and
 * the rules it follows, sit together in management; programming, QA, cyber security and docs, who build and check it, in
 * engineering; and the architect, who designs the system, and DevOps, who runs it, in systems.
 */
export const SHARED_ROOM_OF_DEPARTMENT: Partial<Record<string, string>> = {
  ba: MANAGEMENT_ROOM.id,
  hr: MANAGEMENT_ROOM.id,
  pm: MANAGEMENT_ROOM.id,
  po: MANAGEMENT_ROOM.id,
  "cyber-security": ENGINEERING_ROOM.id,
  docs: ENGINEERING_ROOM.id,
  programming: ENGINEERING_ROOM.id,
  qa: ENGINEERING_ROOM.id,
  architect: SYSTEMS_ROOM.id,
  devops: SYSTEMS_ROOM.id
};

/**
 * The order departments take their desks in a shared room, so each sits together: the four
 * programmers fill one pod in engineering, and QA, cyber security and docs the next.
 */
export const SEATING_ORDER_OF_DEPARTMENT = [
  "pm",
  "po",
  "ba",
  "hr",
  "programming",
  "qa",
  "cyber-security",
  "docs",
  "architect",
  "devops"
];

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
