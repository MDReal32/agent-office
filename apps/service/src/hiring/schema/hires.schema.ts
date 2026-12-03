import { z } from "zod";

import { rosterAgentSchema } from "../../roster/schema/roster-agent.schema";
import { rosterRoomSchema } from "../../roster/schema/roster-room.schema";

export const hiresSchema = z.array(
  z.strictObject({
    agent: rosterAgentSchema,
    room: rosterRoomSchema.nullable(),
    pullRequest: z.strictObject({ number: z.number().int().positive(), url: z.url() })
  })
);
