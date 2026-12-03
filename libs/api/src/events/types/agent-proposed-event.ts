import type { AgentProposal } from "../../roster/types/agent-proposal";
import type { OFFICE_EVENT } from "../const";

/**
 * An agent proposed an agent: the superadmin's page opens it in the rooms and agents editor.
 */
export interface AgentProposedEvent {
  type: typeof OFFICE_EVENT.agentProposed;
  proposal: AgentProposal;
}
