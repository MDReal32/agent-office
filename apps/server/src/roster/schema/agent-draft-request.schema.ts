import { AGENT_DRAFT_AUTHOR, ROSTER_ID_PATTERN } from "@agent-office/api";
import { z } from "zod";

import { AGENT_DRAFT_MAX_MESSAGES } from "../const";
import { agentDraftMessageSchema } from "./agent-draft-message.schema";
import { unfinishedAgentSchema } from "./unfinished-agent.schema";

export const agentDraftRequestSchema = z.strictObject({
  messages: z
    .array(agentDraftMessageSchema)
    .min(1)
    .max(AGENT_DRAFT_MAX_MESSAGES)
    .refine(messages => messages.at(-1)?.author === AGENT_DRAFT_AUTHOR.founder, "the last message is the founder's"),
  current: z
    .strictObject({
      roomId: z.string().max(200).nullable(),
      agent: unfinishedAgentSchema
    })
    .nullable(),
  editing: z.string().regex(ROSTER_ID_PATTERN).nullable()
});
