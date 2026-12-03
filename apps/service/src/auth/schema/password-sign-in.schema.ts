import { z } from "zod";

export const passwordSignInSchema = z.object({
  email: z.email(),
  password: z.string().min(1)
});
