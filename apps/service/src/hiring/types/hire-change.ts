import type { RosterRoom } from "@agent-office/api";

/**
 * What a hire's pull request changes: the new agent's file, at its path in the repository, and the
 * room whose departments `office.yml` gets, null when its department sits in a room already.
 */
export interface HireChange {
  agentPath: string;
  agentFile: string;
  room: RosterRoom | null;
}
