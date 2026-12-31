import type { Occupant } from "@agent-office/api";

import type { DeskState } from "./types/desk-state";

/**
 * An agent is always at its desk; a founder sits at theirs only while the floor plan or a
 * `presence.changed` event says they have the office page open.
 */
export const createDeskState = (occupant: Occupant, present = occupant.kind === "agent"): DeskState => ({
  occupant,
  present,
  status: "idle",
  assignment: null,
  tool: null,
  toolDetail: null,
  browserPage: null,
  progress: null,
  summary: null,
  usage: null,
  refusedTool: null,
  officeWork: new Map(),
  isAtSomethingElse: false
});
