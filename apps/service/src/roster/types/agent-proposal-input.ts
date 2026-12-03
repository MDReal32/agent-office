import type { z } from "zod";

import type { agentProposalInputSchema } from "../schema/agent-proposal-input.schema";

export type AgentProposalInput = z.infer<typeof agentProposalInputSchema>;
