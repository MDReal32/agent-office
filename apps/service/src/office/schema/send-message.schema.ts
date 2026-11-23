import { z } from "zod";

import { MAX_MESSAGE_LENGTH } from "../const";

export const sendMessageSchema = z.object({
  text: z.string().trim().min(1).max(MAX_MESSAGE_LENGTH)
});
