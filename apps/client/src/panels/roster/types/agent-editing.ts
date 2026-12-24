import type { AgentDraft, AgentDraftMessage, RosterAgent } from "@agent-office/api";

/**
 * `proposalId` is the proposal the form was opened from, null for an agent the superadmin opened.
 * `openedRoomId` is the room `existing` sat in when the form opened, null for the lobby or a new agent.
 */
export interface AgentEditing {
  kind: "agent";
  proposalId: string | null;
  existing: RosterAgent | null;
  openedRoomId: string | null;
  draft: AgentDraft;
  messages: AgentDraftMessage[];
}
