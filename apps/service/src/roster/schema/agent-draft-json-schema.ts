import { z } from "zod";

import { rosterAgentSchema } from "./roster-agent.schema";

/**
 * Claude Code refuses zod's default JSON Schema draft, 2020-12, so the schema targets draft-07.
 */
export const AGENT_DRAFT_JSON_SCHEMA = z.toJSONSchema(rosterAgentSchema, { target: "draft-07" });
