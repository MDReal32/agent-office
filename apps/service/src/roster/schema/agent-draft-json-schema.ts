import { z } from "zod";

import { agentDraftAnswerSchema } from "./agent-draft-answer.schema";

/**
 * Claude Code refuses zod's default JSON Schema draft, 2020-12, so the schema targets draft-07.
 */
export const AGENT_DRAFT_JSON_SCHEMA = z.toJSONSchema(agentDraftAnswerSchema, { target: "draft-07" });
