import type { RosterAgent } from "./roster-agent";
import type { RosterRoom } from "./roster-room";

/**
 * Everything the page edits: the workspace's rooms and agents. `coordinator` is the id the office's
 * coordinator has, which no agent may take.
 */
export interface Roster {
  rooms: RosterRoom[];
  agents: RosterAgent[];
  coordinator: string;
}
