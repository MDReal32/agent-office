import { z } from "zod";

export const githubCheckResponseSchema = z.looseObject({ error: z.string().optional() });
