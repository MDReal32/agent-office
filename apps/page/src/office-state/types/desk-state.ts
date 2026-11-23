import type { Occupant, WorkUsage } from "@example-org/office-api";

import type { DeskStatus } from "./desk-status";

/**
 * What one occupant's desk shows. `refusedTool` is the last tool call the office refused while the
 * agents can only read the repository.
 */
export interface DeskState {
  occupant: Occupant;
  status: DeskStatus;
  assignment: string | null;
  tool: string | null;
  progress: string | null;
  summary: string | null;
  usage: WorkUsage | null;
  refusedTool: string | null;
}
