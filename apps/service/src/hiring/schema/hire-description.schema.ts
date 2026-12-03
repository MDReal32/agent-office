import { z } from "zod";

export const hireDescriptionSchema = z.strictObject({
  branch: z
    .string()
    .regex(/^[a-z0-9][a-z0-9._/-]*$/)
    .max(120),
  commitMessage: z.string().trim().min(1),
  title: z.string().trim().min(1).max(200),
  body: z.string().trim().min(1),
  announcement: z.string().trim().min(1)
});
