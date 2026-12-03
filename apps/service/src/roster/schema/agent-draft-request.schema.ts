import { ROSTER_ID_PATTERN } from "@agent-office/api";
import { z } from "zod";

import { AGENT_BRIEF_MAX_LENGTH } from "../const";

export const agentDraftRequestSchema = z.strictObject({
  roomId: z.string().regex(ROSTER_ID_PATTERN),
  department: z.string().regex(ROSTER_ID_PATTERN),
  brief: z.string().trim().min(1).max(AGENT_BRIEF_MAX_LENGTH)
});
