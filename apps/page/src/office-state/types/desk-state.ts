import type { Occupant, WorkUsage } from "@example-org/office-api";

import type { DeskStatus } from "./desk-status";

/**
 * What one occupant's desk shows. `present` is false for a founder who doesn't have the office page
 * open, whose desk then stands empty. `refusedTool` is the last tool call the office refused while the
 * agents can only read the repository.
 */
export interface DeskState {
  occupant: Occupant;
  present: boolean;
  status: DeskStatus;
  assignment: string | null;
  tool: string | null;
  progress: string | null;
  summary: string | null;
  usage: WorkUsage | null;
  refusedTool: string | null;
}
