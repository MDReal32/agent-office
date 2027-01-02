import type { AgentProposal } from "../../roster/types/agent-proposal";
import type { OFFICE_EVENT } from "../const";

/**
 * An agent proposed an agent: the page opens it in the rooms and agents editor, a new one for everyone
 * and a change to a saved one for the superadmin.
 */
export interface AgentProposedEvent {
  type: typeof OFFICE_EVENT.agentProposed;
  proposal: AgentProposal;
}
