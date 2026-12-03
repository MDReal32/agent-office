import { z } from "zod";

export const settingRowSchema = z.object({ name: z.string(), value: z.string() });
