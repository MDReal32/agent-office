import type { RosterAgent, RosterRoom } from "@agent-office/api";

interface RoomEditing {
  kind: "room";
  room: RosterRoom | null;
}

interface AgentEditing {
  kind: "agent";
  agent: RosterAgent | null;
}

/**
 * The room or agent whose form is open, null in it for a new one.
 */
export type RosterEditing = RoomEditing | AgentEditing;
