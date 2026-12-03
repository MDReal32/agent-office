import { z } from "zod";

export const sessionRowSchema = z.object({ session_id: z.string().min(1) });
