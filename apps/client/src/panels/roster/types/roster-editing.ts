import type { AgentDraft, AgentDraftMessage, RosterAgent, RosterRoom } from "@agent-office/api";

interface RoomEditing {
  kind: "room";
  room: RosterRoom | null;
}

interface AgentEditing {
  kind: "agent";
  existing: RosterAgent | null;
  draft: AgentDraft;
  messages: AgentDraftMessage[];
}

/**
 * The form that is open: a room, null in it for a new one, or an agent with the conversation in which
 * Claude shapes it, `existing` null for a new one.
 */
export type RosterEditing = RoomEditing | AgentEditing;
