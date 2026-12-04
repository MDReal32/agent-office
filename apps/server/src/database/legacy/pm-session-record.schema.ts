import { z } from "zod";

export const pmSessionRecordSchema = z.object({
  sessionId: z.string().min(1)
});
