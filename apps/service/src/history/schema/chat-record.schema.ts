import { OFFICE_EVENT } from "@example-org/office-api";
import { z } from "zod";

export const chatRecordSchema = z.object({
  type: z.literal(OFFICE_EVENT.chatMessage),
  actorId: z.string(),
  text: z.string(),
  conversationId: z.string().nullable(),
  imageIds: z.array(z.string()).optional()
});
