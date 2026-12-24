import type { AgentChanges } from "./agent-changes";

/**
 * An agent as its form saves it, with the room its department belongs to, as in `AgentDraft`. `replaces`
 * is the agent as the form opened it: the office refuses the save when the agent has changed since.
 */
export interface AgentEdit {
  roomId: string | null;
  agent: AgentChanges;
  replaces: AgentChanges;
}
