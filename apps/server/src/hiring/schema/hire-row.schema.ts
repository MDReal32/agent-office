import { z } from "zod";

import { jsonTextSchema } from "../../database/schema/json-text.schema";
import { rosterAgentSchema } from "../../roster/schema/roster-agent.schema";
import { rosterRoomSchema } from "../../roster/schema/roster-room.schema";

export const hireRowSchema = z.object({
  agent: jsonTextSchema(rosterAgentSchema),
  room: jsonTextSchema(rosterRoomSchema).nullable(),
  pull_request_number: z.number().int().positive(),
  pull_request_url: z.url()
});
