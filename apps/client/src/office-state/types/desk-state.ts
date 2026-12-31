import type { Occupant, WorkUsage } from "@agent-office/api";

import type { DeskStatus } from "./desk-status";

/**
 * What one occupant's desk shows. `present` is false for a founder who doesn't have the office page
 * open, whose desk then stands empty. `toolDetail` is what the tool is called with, and `browserPage` the
 * page last opened in the browser for this work. `refusedTool` is the last tool call the office refused while
 * the agents can only read the repository. `officeWork` holds the assignments of the office's own work open
 * here by its id, and `isAtSomethingElse` tells whether they are at anything else, such as a turn in the chat.
 */
export interface DeskState {
  occupant: Occupant;
  present: boolean;
  status: DeskStatus;
  assignment: string | null;
  tool: string | null;
  toolDetail: string | null;
  browserPage: string | null;
  progress: string | null;
  summary: string | null;
  usage: WorkUsage | null;
  refusedTool: string | null;
  officeWork: ReadonlyMap<string, string>;
  isAtSomethingElse: boolean;
}
