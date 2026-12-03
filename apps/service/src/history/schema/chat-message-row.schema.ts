import { z } from "zod";

import { jsonTextSchema } from "../../database/schema/json-text.schema";

export const chatMessageRowSchema = z.object({
  id: z.number().int(),
  actor_id: z.string(),
  text: z.string(),
  conversation_id: z.string().nullable(),
  image_ids: jsonTextSchema(z.array(z.string())).nullable()
});
