import type { z } from "zod";

import type { agentDraftRequestSchema } from "../schema/agent-draft-request.schema";

/**
 * The request as the office accepts it: the agent so far may still be half filled in, unlike the
 * finished agent `AgentDraftRequest` describes.
 */
export type UnfinishedDraftRequest = z.infer<typeof agentDraftRequestSchema>;
