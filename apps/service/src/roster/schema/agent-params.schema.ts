import { z } from "zod";

export const agentParamsSchema = z.strictObject({
  agentId: z.string().min(1)
});
