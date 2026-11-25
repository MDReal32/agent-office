import { z } from "zod";

export const githubUserSchema = z.object({
  id: z.number().int().positive(),
  login: z.string().min(1)
});

export type GithubUser = z.infer<typeof githubUserSchema>;
