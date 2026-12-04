import { ROSTER_ID_PATTERN } from "@agent-office/api";
import { z } from "zod";

import { agentChangesSchema } from "./agent-changes.schema";

export const rosterAgentSchema = agentChangesSchema.extend({
  id: z.string().regex(ROSTER_ID_PATTERN)
});
