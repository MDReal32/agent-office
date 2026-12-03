import { z } from "zod";

export const schemaVersionRowSchema = z.object({ version: z.number().int().nonnegative() });
