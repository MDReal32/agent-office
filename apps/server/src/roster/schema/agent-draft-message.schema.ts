import { AGENT_DRAFT_AUTHOR } from "@agent-office/api";
import { z } from "zod";

import { AGENT_DRAFT_MESSAGE_MAX_LENGTH } from "../const";

export const agentDraftMessageSchema = z.strictObject({
  author: z.enum(AGENT_DRAFT_AUTHOR),
  text: z.string().trim().min(1).max(AGENT_DRAFT_MESSAGE_MAX_LENGTH)
});
