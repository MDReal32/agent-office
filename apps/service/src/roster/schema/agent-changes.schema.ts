import { ROSTER_ID_PATTERN } from "@agent-office/api";
import { z } from "zod";

import { personSchema } from "../../floor-plan/schema/person.schema";

export const agentChangesSchema = z.strictObject({
  description: z.string().trim().min(1),
  department: z.string().regex(ROSTER_ID_PATTERN).nullable(),
  model: z.string().trim().min(1).nullable(),
  tools: z.array(z.string().trim().min(1)),
  person: personSchema.nullable(),
  instructions: z.string()
});
