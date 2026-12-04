import { ROSTER_ID_PATTERN } from "@agent-office/api";
import { z } from "zod";

import { rosterAgentSchema } from "./roster-agent.schema";

export const agentDraftAnswerSchema = z.strictObject({
  reply: z.string().trim().min(1),
  roomId: z.string().regex(ROSTER_ID_PATTERN).nullable(),
  agent: rosterAgentSchema
});
