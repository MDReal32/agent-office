import type { AgentDraft, RosterAgent, RosterRoom } from "@agent-office/api";

import type { RosterChange } from "./roster-change";

export interface SaveAgentDraftParams {
  draft: AgentDraft;
  existing: RosterAgent | null;
  rooms: RosterRoom[];
  change: RosterChange;
}
