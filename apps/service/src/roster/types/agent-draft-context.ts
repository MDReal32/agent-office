import type { AgentDraftRequest, RosterAgent, RosterRoom } from "@agent-office/api";

/**
 * What Claude is told when drafting an agent: the request, the room it is for, the agents already in
 * the office, and the workspace's own `CLAUDE.md`, null when it has none.
 */
export interface AgentDraftContext {
  request: AgentDraftRequest;
  room: RosterRoom;
  agents: RosterAgent[];
  coordinator: string;
  projectNotes: string | null;
}
