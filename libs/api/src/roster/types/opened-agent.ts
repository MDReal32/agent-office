import type { AgentChanges } from "./agent-changes";

/**
 * A saved agent as a form opened it, with the room its department sat in then, null for the lobby.
 */
export interface OpenedAgent {
  roomId: string | null;
  agent: AgentChanges;
}
