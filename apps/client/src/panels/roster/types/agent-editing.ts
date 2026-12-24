import type { AgentDraft, AgentDraftMessage, RosterAgent } from "@agent-office/api";

/**
 * `proposalId` is the proposal the form was opened from, null for an agent the superadmin opened.
 */
export interface AgentEditing {
  kind: "agent";
  proposalId: string | null;
  existing: RosterAgent | null;
  draft: AgentDraft;
  messages: AgentDraftMessage[];
}
