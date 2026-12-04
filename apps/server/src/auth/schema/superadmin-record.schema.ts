import { z } from "zod";

export const superadminRecordSchema = z.object({ login: z.string().min(1) });
