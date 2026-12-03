import type { AgentDraft } from "./agent-draft";

/**
 * An agent an agent of the office, such as HR, proposes for the founders to check and save from the
 * page. `existing` is the id of the saved agent it changes, null for a new one, and `note` what the
 * proposer says about it.
 */
export interface AgentProposal {
  id: string;
  proposedBy: string;
  note: string;
  existing: string | null;
  draft: AgentDraft;
}
