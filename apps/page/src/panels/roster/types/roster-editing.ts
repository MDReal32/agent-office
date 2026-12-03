import type { RosterAgent, RosterRoom } from "@agent-office/api";

interface RoomEditing {
  kind: "room";
  room: RosterRoom | null;
}

interface AgentEditing {
  kind: "agent";
  agent: RosterAgent | null;
}

interface AgentDrafting {
  kind: "drafting";
  room: RosterRoom;
}

interface DraftedAgentEditing {
  kind: "drafted";
  room: RosterRoom;
  draft: RosterAgent;
}

/**
 * The form that is open: a room or agent, null in it for a new one; a request to Claude for a new
 * agent in a room; or the agent Claude drafted, to be checked and saved.
 */
export type RosterEditing = RoomEditing | AgentEditing | AgentDrafting | DraftedAgentEditing;
