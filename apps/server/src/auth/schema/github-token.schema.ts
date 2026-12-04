import { z } from "zod";

export const githubTokenSchema = z.object({
  code: z.string().min(1),
  state: z.string().min(1)
});
