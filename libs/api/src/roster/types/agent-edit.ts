import type { AgentChanges } from "./agent-changes";
import type { OpenedAgent } from "./opened-agent";

/**
 * An agent as its form saves it, with the room its department belongs to, as in `AgentDraft`. The office
 * refuses the save when the agent is no longer as in `replaces`, or when the form moved it and its room
 * is no longer that one. A form that moved nothing leaves the rooms alone.
 */
export interface AgentEdit {
  roomId: string | null;
  agent: AgentChanges;
  replaces: OpenedAgent;
}
