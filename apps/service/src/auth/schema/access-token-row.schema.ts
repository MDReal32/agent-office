import { z } from "zod";

export const accessTokenRowSchema = z.object({ founder_desk_id: z.string().min(1) });
