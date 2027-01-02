import type { AgentProposal } from "@agent-office/api";

import type { OfficeState } from "./types/office-state";

/**
 * Adds a proposal after the ones before it, once, since a page that connects again is sent the same
 * proposals again.
 */
export const appendAgentProposal = (state: OfficeState, proposal: AgentProposal) => {
  if (state.agentProposals.some(({ id }) => id === proposal.id)) {
    return state;
  }

  return { ...state, agentProposals: [...state.agentProposals, proposal] };
};
