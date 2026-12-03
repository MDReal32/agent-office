import type { RosterRoom } from "@agent-office/api";

import type { AgentProposalInput } from "./agent-proposal-input";

export interface AgentProposalContext {
  id: string;
  proposedBy: string;
  input: AgentProposalInput;
  rooms: RosterRoom[];
}
