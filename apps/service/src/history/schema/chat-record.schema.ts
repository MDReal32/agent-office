import { OFFICE_EVENT } from "@agent-office/api";
import { z } from "zod";

export const chatRecordSchema = z.object({
  type: z.literal(OFFICE_EVENT.chatMessage),
  actorId: z.string(),
  text: z.string(),
  conversationId: z.string().nullable(),
  imageIds: z.array(z.string()).optional()
});
