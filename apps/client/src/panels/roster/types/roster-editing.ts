import type { AgentEditing } from "./agent-editing";
import type { RoomEditing } from "./room-editing";

/**
 * The form that is open: a room, null in it for a new one, or an agent with the conversation in which
 * Claude shapes it, `existing` null for a new one.
 */
export type RosterEditing = RoomEditing | AgentEditing;
