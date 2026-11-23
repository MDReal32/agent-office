import type { Occupant } from "@example-org/office-api";

import type { DeskState } from "./types/desk-state";

export const createDeskState = (occupant: Occupant): DeskState => ({
  occupant,
  status: "idle",
  assignment: null,
  tool: null,
  progress: null,
  summary: null,
  usage: null,
  refusedTool: null
});
