import type { AgentDraft, RosterAgent } from "@agent-office/api";

/**
 * Whether an agent's form moves it: a saved agent's room or department is no longer the one the form
 * opened with. A new agent is always placed.
 */
export const hasPlacementChanged = (draft: AgentDraft, existing: RosterAgent | null, openedRoomId: string | null) =>
  !existing || draft.roomId !== openedRoomId || draft.agent.department !== existing.department;
