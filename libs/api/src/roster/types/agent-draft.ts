import type { RosterAgent } from "./roster-agent";

/**
 * An agent being shaped before it is saved, with the room its department belongs to: a room the office
 * has, or a new one created on save. `roomId` is null for an agent with no department, who sits in the
 * lobby.
 */
export interface AgentDraft {
  roomId: string | null;
  agent: RosterAgent;
}
