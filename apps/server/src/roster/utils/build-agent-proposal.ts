import type { AgentProposal } from "@agent-office/api";

import type { AgentProposalContext } from "../types/agent-proposal-context";

/**
 * A changed agent keeps its id, and a department another room already holds keeps that room.
 */
export const buildAgentProposal = ({ id, proposedBy, input, rooms }: AgentProposalContext) => {
  const agent = input.changing ? { ...input.agent, id: input.changing } : input.agent;
  const holder = rooms.find(({ departments }) => agent.department !== null && departments.includes(agent.department));
  const roomId = agent.department === null ? null : (holder?.id ?? input.roomId);

  return {
    id,
    proposedBy,
    note: input.note,
    existing: input.changing,
    draft: { roomId, agent }
  } satisfies AgentProposal;
};
