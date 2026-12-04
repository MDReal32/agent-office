import { ROSTER_ID_PATTERN } from "@agent-office/api";
import { z } from "zod";

import { rosterAgentSchema } from "./roster-agent.schema";

export const agentDraftSchema = z.strictObject({
  roomId: z.string().regex(ROSTER_ID_PATTERN).nullable(),
  agent: rosterAgentSchema
});
