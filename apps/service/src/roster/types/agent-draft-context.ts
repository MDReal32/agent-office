import type { RosterAgent, RosterRoom } from "@agent-office/api";

import type { UnfinishedDraftRequest } from "./unfinished-draft-request";

/**
 * What Claude is told when shaping an agent: the conversation and the agent so far, the office's rooms
 * and its other agents, and the workspace's own `CLAUDE.md`, null when it has none.
 */
export interface AgentDraftContext {
  request: UnfinishedDraftRequest;
  rooms: RosterRoom[];
  agents: RosterAgent[];
  coordinator: string;
  projectNotes: string | null;
}
