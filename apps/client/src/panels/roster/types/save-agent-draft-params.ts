import type { AgentDraft, RosterAgent } from "@agent-office/api";

import type { RosterChange } from "./roster-change";

export interface SaveAgentDraftParams {
  draft: AgentDraft;
  existing: RosterAgent | null;
  openedRoomId: string | null;
  change: RosterChange;
}
