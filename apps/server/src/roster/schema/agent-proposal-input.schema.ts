import { ROSTER_ID_PATTERN } from "@agent-office/api";
import { z } from "zod";

import { AGENT_DRAFT_MESSAGE_MAX_LENGTH } from "../const";
import { rosterAgentSchema } from "./roster-agent.schema";

/**
 * The office tool's input, as the shape the Agent SDK's `tool` takes.
 */
export const agentProposalInputShape = {
  roomId: z.string().regex(ROSTER_ID_PATTERN).nullable(),
  changing: z.string().regex(ROSTER_ID_PATTERN).nullable(),
  note: z.string().max(AGENT_DRAFT_MESSAGE_MAX_LENGTH),
  agent: rosterAgentSchema
};

export const agentProposalInputSchema = z.strictObject(agentProposalInputShape);
