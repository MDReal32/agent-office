import { AGENT_DRAFT_AUTHOR, type AgentProposal, type RosterAgent } from "@agent-office/api";

import type { AgentEditing } from "../types/agent-editing";

/**
 * The agent form as a proposal fills it, with the proposer's note as the first message of its chat.
 */
export const toProposalEditing = (proposal: AgentProposal, proposerName: string | null, agents: RosterAgent[]) =>
  ({
    kind: "agent",
    proposalId: proposal.id,
    existing: agents.find(({ id }) => id === proposal.existing) ?? null,
    draft: proposal.draft,
    messages: [
      {
        author: AGENT_DRAFT_AUTHOR.claude,
        text: `${proposerName ?? proposal.proposedBy} proposed this agent${proposal.note ? `: ${proposal.note}` : "."} Check it, ask me for changes, then save it.`
      }
    ]
  }) satisfies AgentEditing;
